// Docker服务
use crate::models::{CommandResult, DockerContainer, DockerImage};
use anyhow::{Context, Result};
use bollard::container::{
    Config, CreateContainerOptions, ListContainersOptions, LogOutput, LogsOptions,
    RemoveContainerOptions, StartContainerOptions, StopContainerOptions,
};
use bollard::exec::{CreateExecOptions, StartExecResults};
use bollard::image::{BuildImageOptions, ListImagesOptions, RemoveImageOptions};
use bollard::Docker;
use futures_util::StreamExt;
use std::path::Path;
use tokio::sync::mpsc;

pub struct DockerService {
    client: Option<Docker>,
}

impl DockerService {
    pub fn new() -> Self {
        // 尝试多个可能的 Docker socket 路径
        let home_socket = format!("{}/.docker/run/docker.sock", std::env::var("HOME").unwrap_or_default());
        let socket_paths: Vec<&str> = vec![
            "/var/run/docker.sock",
            &home_socket,
            "/Users/Shared/.docker/run/docker.sock",
        ];

        let mut client = None;

        // 首先尝试默认连接
        match Docker::connect_with_local_defaults() {
            Ok(c) => {
                println!("Docker 客户端使用默认配置创建成功");
                client = Some(c);
            }
            Err(e) => {
                println!("Docker 默认连接失败: {}, 尝试其他 socket 路径", e);

                // 尝试不同的 socket 路径
                for path in socket_paths {
                    if std::path::Path::new(path).exists() {
                        match Docker::connect_with_socket(path, 120, bollard::API_DEFAULT_VERSION) {
                            Ok(c) => {
                                println!("Docker 客户端使用 socket {} 创建成功", path);
                                client = Some(c);
                                break;
                            }
                            Err(e) => {
                                println!("Docker 连接 {} 失败: {}", path, e);
                            }
                        }
                    }
                }
            }
        }

        if client.is_none() {
            println!("所有 Docker 连接方式均失败");
        }

        Self { client }
    }

    /// 检查Docker是否可用
    pub async fn check_status(&self) -> Result<bool> {
        match &self.client {
            Some(client) => {
                match client.ping().await {
                    Ok(_) => {
                        println!("Docker ping 成功");
                        Ok(true)
                    }
                    Err(e) => {
                        println!("Docker ping 失败: {}", e);
                        Err(anyhow::anyhow!("无法连接Docker: {}", e))
                    }
                }
            }
            None => {
                println!("Docker 客户端未初始化");
                Ok(false)
            }
        }
    }

    fn get_client(&self) -> Result<&Docker> {
        self.client.as_ref().context("Docker未连接")
    }

    /// 列出镜像
    pub async fn list_images(&self) -> Result<Vec<DockerImage>> {
        let client = self.get_client()?;
        let options = ListImagesOptions::<String> {
            all: false,
            ..Default::default()
        };

        let images = client.list_images(Some(options)).await?;

        Ok(images
            .into_iter()
            .map(|img| DockerImage {
                id: img.id.chars().take(12).collect(),
                tags: img.repo_tags,
                size: img.size as u64,
                created: img.created.to_string(),
            })
            .collect())
    }

    /// 删除镜像
    pub async fn remove_image(&self, image_id: &str, force: bool) -> Result<()> {
        let client = self.get_client()?;
        let options = RemoveImageOptions {
            force,
            ..Default::default()
        };
        client.remove_image(image_id, Some(options), None).await?;
        Ok(())
    }

    /// 构建镜像
    pub async fn build_image(
        &self,
        dockerfile_path: &Path,
        tag: &str,
        progress_tx: mpsc::Sender<String>,
    ) -> Result<String> {
        let client = self.get_client()?;

        // 读取Dockerfile所在目录
        let context_dir = dockerfile_path
            .parent()
            .context("无效的Dockerfile路径")?;

        // 创建tar上下文 - 使用 spawn_blocking 避免阻塞
        let context_dir_owned = context_dir.to_path_buf();
        let tar_data = tokio::task::spawn_blocking(move || {
            Self::create_build_context_static(&context_dir_owned)
        })
        .await
        .map_err(|e| anyhow::anyhow!("创建构建上下文任务失败: {}", e))??;

        let options = BuildImageOptions {
            dockerfile: "Dockerfile",
            t: tag,
            rm: true,
            ..Default::default()
        };

        let mut stream = client.build_image(options, None, Some(tar_data.into()));

        while let Some(result) = stream.next().await {
            match result {
                Ok(output) => {
                    if let Some(stream) = output.stream {
                        let _ = progress_tx.send(stream).await;
                    }
                    if let Some(error) = output.error {
                        return Err(anyhow::anyhow!("构建失败: {}", error));
                    }
                }
                Err(e) => {
                    return Err(anyhow::anyhow!("构建错误: {}", e));
                }
            }
        }

        Ok(tag.to_string())
    }

    /// 创建构建上下文tar (静态方法，用于 spawn_blocking)
    fn create_build_context_static(dir: &Path) -> Result<Vec<u8>> {
        use tar::Builder;

        let mut tar_data = Vec::new();
        {
            let mut builder = Builder::new(&mut tar_data);
            builder.append_dir_all(".", dir)?;
            builder.finish()?;
        }
        Ok(tar_data)
    }

    /// 列出容器
    pub async fn list_containers(&self, all: bool) -> Result<Vec<DockerContainer>> {
        let client = self.get_client()?;

        let options: ListContainersOptions<String> = ListContainersOptions {
            all,
            ..Default::default()
        };

        let containers = client.list_containers(Some(options)).await?;

        Ok(containers
            .into_iter()
            .map(|c| DockerContainer {
                id: c.id.unwrap_or_default().chars().take(12).collect(),
                name: c
                    .names
                    .unwrap_or_default()
                    .first()
                    .cloned()
                    .unwrap_or_default()
                    .trim_start_matches('/')
                    .to_string(),
                image: c.image.unwrap_or_default(),
                status: c.status.unwrap_or_default(),
                state: c.state.unwrap_or_default(),
                created: c.created.unwrap_or_default().to_string(),
            })
            .collect())
    }

    /// 创建容器
    pub async fn create_container(
        &self,
        name: &str,
        image: &str,
        working_dir: Option<&str>,
    ) -> Result<String> {
        let client = self.get_client()?;

        let config = Config {
            image: Some(image),
            working_dir,
            tty: Some(true),
            open_stdin: Some(true),
            ..Default::default()
        };

        let options = CreateContainerOptions {
            name,
            platform: None,
        };

        let response = client.create_container(Some(options), config).await?;
        Ok(response.id)
    }

    /// 启动容器
    pub async fn start_container(&self, container_id: &str) -> Result<()> {
        let client = self.get_client()?;
        client
            .start_container(container_id, None::<StartContainerOptions<String>>)
            .await?;
        Ok(())
    }

    /// 停止容器
    pub async fn stop_container(&self, container_id: &str) -> Result<()> {
        let client = self.get_client()?;
        client
            .stop_container(container_id, Some(StopContainerOptions { t: 10 }))
            .await?;
        Ok(())
    }

    /// 删除容器
    pub async fn remove_container(&self, container_id: &str, force: bool) -> Result<()> {
        let client = self.get_client()?;
        client
            .remove_container(
                container_id,
                Some(RemoveContainerOptions {
                    force,
                    ..Default::default()
                }),
            )
            .await?;
        Ok(())
    }

    /// 获取容器日志
    pub async fn get_logs(&self, container_id: &str, tail: Option<usize>) -> Result<String> {
        let client = self.get_client()?;

        let options = LogsOptions::<String> {
            stdout: true,
            stderr: true,
            tail: tail.map(|t| t.to_string()).unwrap_or_else(|| "all".to_string()),
            ..Default::default()
        };

        let mut stream = client.logs(container_id, Some(options));
        let mut logs = String::new();

        while let Some(result) = stream.next().await {
            match result {
                Ok(output) => match output {
                    LogOutput::StdOut { message } | LogOutput::StdErr { message } => {
                        logs.push_str(&String::from_utf8_lossy(&message));
                    }
                    _ => {}
                },
                Err(e) => {
                    return Err(anyhow::anyhow!("获取日志失败: {}", e));
                }
            }
        }

        Ok(logs)
    }

    /// 在容器中执行命令
    pub async fn exec_command(
        &self,
        container_id: &str,
        cmd: Vec<&str>,
    ) -> Result<CommandResult> {
        let client = self.get_client()?;

        let exec = client
            .create_exec(
                container_id,
                CreateExecOptions {
                    cmd: Some(cmd),
                    attach_stdout: Some(true),
                    attach_stderr: Some(true),
                    ..Default::default()
                },
            )
            .await?;

        let mut stdout = String::new();
        let mut stderr = String::new();

        if let StartExecResults::Attached { mut output, .. } =
            client.start_exec(&exec.id, None).await?
        {
            while let Some(result) = output.next().await {
                match result {
                    Ok(LogOutput::StdOut { message }) => {
                        stdout.push_str(&String::from_utf8_lossy(&message));
                    }
                    Ok(LogOutput::StdErr { message }) => {
                        stderr.push_str(&String::from_utf8_lossy(&message));
                    }
                    _ => {}
                }
            }
        }

        // 获取退出码
        let inspect = client.inspect_exec(&exec.id).await?;
        let exit_code = inspect.exit_code.map(|c| c as i32);

        Ok(CommandResult {
            success: exit_code == Some(0),
            stdout,
            stderr,
            exit_code,
        })
    }
}

impl Default for DockerService {
    fn default() -> Self {
        Self::new()
    }
}
