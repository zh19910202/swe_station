// 压缩解压服务
use crate::models::ArchiveFormat;
use anyhow::{Context, Result};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use tar::{Archive as TarArchive, Builder as TarBuilder};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

pub struct ArchiveService;

impl ArchiveService {
    pub fn new() -> Self {
        Self
    }

    /// 解压文件
    pub fn extract(&self, archive_path: &Path, dest_dir: &Path) -> Result<PathBuf> {
        let ext = archive_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        // 检查是否是.tar.gz
        let format = if archive_path.to_string_lossy().ends_with(".tar.gz") {
            ArchiveFormat::TarGz
        } else {
            ArchiveFormat::from_extension(ext)
                .context(format!("不支持的压缩格式: {}", ext))?
        };

        fs::create_dir_all(dest_dir)?;

        match format {
            ArchiveFormat::Zip => self.extract_zip(archive_path, dest_dir),
            ArchiveFormat::TarGz => self.extract_tar_gz(archive_path, dest_dir),
            ArchiveFormat::Tar => self.extract_tar(archive_path, dest_dir),
            ArchiveFormat::SevenZ => self.extract_7z(archive_path, dest_dir),
        }
    }

    /// 创建压缩文件
    pub fn create(
        &self,
        source_dir: &Path,
        output_path: &Path,
        format: ArchiveFormat,
    ) -> Result<PathBuf> {
        match format {
            ArchiveFormat::Zip => self.create_zip(source_dir, output_path),
            ArchiveFormat::TarGz => self.create_tar_gz(source_dir, output_path),
            ArchiveFormat::Tar => self.create_tar(source_dir, output_path),
            ArchiveFormat::SevenZ => self.create_7z(source_dir, output_path),
        }
    }

    // === ZIP ===
    fn extract_zip(&self, archive_path: &Path, dest_dir: &Path) -> Result<PathBuf> {
        let file = File::open(archive_path)?;
        let mut archive = ZipArchive::new(file)?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            let outpath = match file.enclosed_name() {
                Some(path) => dest_dir.join(path),
                None => continue,
            };

            if file.name().ends_with('/') {
                fs::create_dir_all(&outpath)?;
            } else {
                if let Some(p) = outpath.parent() {
                    if !p.exists() {
                        fs::create_dir_all(p)?;
                    }
                }
                let mut outfile = File::create(&outpath)?;
                io::copy(&mut file, &mut outfile)?;
            }

            // 设置文件权限 (Unix)
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = file.unix_mode() {
                    fs::set_permissions(&outpath, fs::Permissions::from_mode(mode))?;
                }
            }
        }

        Ok(dest_dir.to_path_buf())
    }

    fn create_zip(&self, source_dir: &Path, output_path: &Path) -> Result<PathBuf> {
        let file = File::create(output_path)?;
        let mut zip = ZipWriter::new(file);
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(0o755);

        let walkdir = WalkDir::new(source_dir);
        let it = walkdir.into_iter().filter_map(|e| e.ok());

        for entry in it {
            let path = entry.path();
            let name = path.strip_prefix(source_dir).unwrap();

            if path.is_file() {
                zip.start_file(name.to_string_lossy(), options)?;
                let mut f = File::open(path)?;
                io::copy(&mut f, &mut zip)?;
            } else if !name.as_os_str().is_empty() {
                zip.add_directory(name.to_string_lossy(), options)?;
            }
        }

        zip.finish()?;
        Ok(output_path.to_path_buf())
    }

    // === TAR.GZ ===
    fn extract_tar_gz(&self, archive_path: &Path, dest_dir: &Path) -> Result<PathBuf> {
        let file = File::open(archive_path)?;
        let decoder = GzDecoder::new(file);
        let mut archive = TarArchive::new(decoder);
        archive.unpack(dest_dir)?;
        Ok(dest_dir.to_path_buf())
    }

    fn create_tar_gz(&self, source_dir: &Path, output_path: &Path) -> Result<PathBuf> {
        let file = File::create(output_path)?;
        let encoder = GzEncoder::new(file, Compression::default());
        let mut tar = TarBuilder::new(encoder);

        tar.append_dir_all(".", source_dir)?;
        tar.finish()?;

        Ok(output_path.to_path_buf())
    }

    // === TAR ===
    fn extract_tar(&self, archive_path: &Path, dest_dir: &Path) -> Result<PathBuf> {
        let file = File::open(archive_path)?;
        let mut archive = TarArchive::new(file);
        archive.unpack(dest_dir)?;
        Ok(dest_dir.to_path_buf())
    }

    fn create_tar(&self, source_dir: &Path, output_path: &Path) -> Result<PathBuf> {
        let file = File::create(output_path)?;
        let mut tar = TarBuilder::new(file);

        tar.append_dir_all(".", source_dir)?;
        tar.finish()?;

        Ok(output_path.to_path_buf())
    }

    // === 7Z ===
    fn extract_7z(&self, archive_path: &Path, dest_dir: &Path) -> Result<PathBuf> {
        sevenz_rust::decompress_file(archive_path, dest_dir)
            .context("解压7z文件失败")?;
        Ok(dest_dir.to_path_buf())
    }

    fn create_7z(&self, source_dir: &Path, output_path: &Path) -> Result<PathBuf> {
        sevenz_rust::compress_to_path(source_dir, output_path)
            .context("创建7z文件失败")?;
        Ok(output_path.to_path_buf())
    }

    /// 检测压缩格式
    pub fn detect_format(&self, path: &Path) -> Option<ArchiveFormat> {
        let path_str = path.to_string_lossy();
        if path_str.ends_with(".tar.gz") || path_str.ends_with(".tgz") {
            return Some(ArchiveFormat::TarGz);
        }

        path.extension()
            .and_then(|e| e.to_str())
            .and_then(ArchiveFormat::from_extension)
    }
}

impl Default for ArchiveService {
    fn default() -> Self {
        Self::new()
    }
}
