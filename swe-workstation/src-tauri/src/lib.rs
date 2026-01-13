// SWE测试工作站 - Tauri后端
mod commands;
mod models;
mod services;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            // 初始化应用状态
            app.manage(services::AppState::new());

            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 文件管理命令
            commands::file::list_directory,
            commands::file::read_file,
            commands::file::write_file,
            commands::file::create_directory,
            commands::file::delete_path,
            commands::file::rename_path,
            commands::file::extract_archive,
            commands::file::create_archive,
            commands::file::get_file_info,
            // 任务包命令
            commands::task::list_tasks,
            commands::task::import_task,
            commands::task::get_task_detail,
            commands::task::update_task_metadata,
            commands::task::delete_task,
            commands::task::export_task,
            // Docker命令
            commands::docker::check_docker_status,
            commands::docker::list_images,
            commands::docker::remove_image,
            commands::docker::build_image,
            commands::docker::list_containers,
            commands::docker::create_container,
            commands::docker::start_container,
            commands::docker::stop_container,
            commands::docker::remove_container,
            commands::docker::get_container_logs,
            commands::docker::exec_in_container,
            // 测试执行命令
            commands::test::run_verification,
            commands::test::get_test_status,
            commands::test::stop_test,
            commands::test::build_task_image,
            commands::test::run_test_only,
            commands::test::check_task_image,
            // GitHub命令
            commands::github::set_github_token,
            commands::github::validate_pr_issue,
            commands::github::cancel_pr_issue_validation,
            commands::github::is_validating_pr_issue,
            commands::github::get_task_pr_issue_urls,
            // 终端命令
            commands::terminal::create_terminal_session,
            commands::terminal::write_to_terminal,
            commands::terminal::resize_terminal,
            commands::terminal::close_terminal_session,
        ])
        .run(tauri::generate_context!())
        .expect("启动应用失败");
}
