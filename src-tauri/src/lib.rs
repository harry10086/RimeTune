pub mod detector;
pub mod deployer;
pub mod backup;
pub mod patcher;
pub mod phrases;
pub mod sync;
pub mod schema_store;

use detector::{inspect_environment, EnvironmentStatus};
use deployer::{trigger_deploy, install_linux_plugins as install_linux_plugins_impl, DeployResult};
use backup::{create_snapshot, list_snapshots, restore_snapshot, compare_diff, BackupSnapshot, DiffItem};
use patcher::{load_unified_config, save_unified_config, save_weasel_config, UnifiedFullConfig};
use phrases::{read_custom_phrases, save_custom_phrases as save_phrases_impl, CustomPhraseItem};
use sync::{
    read_installation_sync_config, save_installation_sync_config,
    trigger_rime_sync as run_rime_sync, RimeSyncConfig,
};

#[tauri::command]
fn get_environment_status() -> EnvironmentStatus {
    inspect_environment()
}

#[tauri::command]
fn get_full_config(user_dir: String) -> UnifiedFullConfig {
    load_unified_config(&user_dir)
}

#[tauri::command]
async fn save_config_and_deploy(
    user_dir: String,
    config: UnifiedFullConfig,
    auto_deploy: bool,
    only_weasel: Option<bool>,
) -> Result<DeployResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let weasel_only = only_weasel.unwrap_or(false);

        // 1. 自动写入备份快照
        let _ = create_snapshot(&user_dir, Some("auto_save"));

        if weasel_only {
            // 仅保存平台前端配置（weasel.custom.yaml / squirrel.custom.yaml / fcitx5.custom.yaml），
            // 不重写 user.yaml、default.custom.yaml 或任何方案 *.custom.yaml
            save_weasel_config(&user_dir, &config)?;
        } else {
            // 2. 安全写入 patch 补丁文件
            save_unified_config(&user_dir, config)?;
        }

        // 3. 按需触发静默重新部署
        if auto_deploy {
            let res = trigger_deploy(None);
            Ok(res)
        } else {
            Ok(DeployResult {
                success: true,
                message: if weasel_only {
                    "外观与应用规则已保存（未触碰方案补丁，未触发重新部署）".to_string()
                } else {
                    "配置已保存至补丁文件（未触发重新部署）".to_string()
                },
                deployer_used: String::new(),
            })
        }
    }).await.map_err(|e| format!("执行保存与部署任务失败: {}", e))?
}

#[tauri::command]
async fn trigger_weasel_deploy(deployer_path: Option<String>) -> DeployResult {
    tauri::async_runtime::spawn_blocking(move || {
        trigger_deploy(deployer_path)
    }).await.unwrap_or_else(|e| DeployResult {
        success: false,
        message: format!("部署任务调度异常: {}", e),
        deployer_used: String::new(),
    })
}

#[tauri::command]
async fn install_linux_plugins() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        install_linux_plugins_impl()
    }).await.map_err(|e| format!("执行安装任务失败: {e}"))?
}

#[tauri::command]
fn get_custom_phrases(user_dir: String, file_name: Option<String>, schema_id: Option<String>) -> (Vec<CustomPhraseItem>, Vec<String>, String) {
    read_custom_phrases(&user_dir, file_name.as_deref(), schema_id.as_deref())
}

#[tauri::command]
fn save_phrases(user_dir: String, items: Vec<CustomPhraseItem>, file_name: Option<String>, schema_id: Option<String>) -> Result<String, String> {
    let _ = create_snapshot(&user_dir, Some("before_phrases_save"));
    save_phrases_impl(&user_dir, items, file_name.as_deref(), schema_id.as_deref())
}

#[tauri::command]
fn get_phrase_files_status(user_dir: String, schema_id: Option<String>) -> Vec<phrases::PhraseFileInfo> {
    phrases::list_phrase_files_info(&user_dir, schema_id.as_deref().unwrap_or(""))
}

#[tauri::command]
fn list_backup_snapshots(user_dir: String) -> Vec<BackupSnapshot> {
    list_snapshots(&user_dir)
}

#[tauri::command]
async fn restore_backup_snapshot(
    user_dir: String,
    snapshot_id: String,
    auto_deploy: Option<bool>,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let msg = restore_snapshot(&user_dir, &snapshot_id)?;
        if auto_deploy.unwrap_or(true) {
            let dep = trigger_deploy(None);
            if dep.success {
                Ok(format!("{}，并已自动重新部署生效", msg))
            } else {
                Ok(format!("{}（自动重新部署未完全成功：{}，请稍后手动点击重新部署）", msg, dep.message))
            }
        } else {
            Ok(msg)
        }
    })
    .await
    .map_err(|e| format!("还原备份任务异常: {}", e))?
}

#[tauri::command]
fn validate_custom_lua_script(
    content: String,
    component_type: String,
) -> patcher::LuaValidationResult {
    patcher::validate_lua_script(&content, &component_type)
}

#[tauri::command]
fn read_custom_lua_script(user_dir: String, file_name: String) -> Result<String, String> {
    patcher::read_custom_lua_script(&user_dir, &file_name)
}

#[tauri::command]
fn save_custom_lua_script(
    user_dir: String,
    name: String,
    content: String,
    component_type: String,
    enabled: bool,
    description: String,
) -> Result<patcher::CustomLuaScriptItem, String> {
    patcher::save_custom_lua_script(&user_dir, &name, &content, &component_type, enabled, &description)
}

#[tauri::command]
fn delete_custom_lua_script(user_dir: String, file_name: String) -> Result<(), String> {
    patcher::delete_custom_lua_script(&user_dir, &file_name)
}

#[tauri::command]
fn export_config_bundle(user_dir: String) -> Result<Option<backup::MigrationBundleResult>, String> {
    let Some(zip_path) = backup::pick_export_bundle_path()? else {
        return Ok(None);
    };
    let res = backup::export_migration_bundle(&user_dir, std::path::Path::new(&zip_path))?;
    Ok(Some(res))
}

#[tauri::command]
fn import_config_bundle(user_dir: String) -> Result<Option<backup::MigrationBundleResult>, String> {
    let Some(zip_path) = backup::pick_import_bundle_path()? else {
        return Ok(None);
    };
    let res = backup::import_migration_bundle(&user_dir, std::path::Path::new(&zip_path))?;
    Ok(Some(res))
}

#[tauri::command]
fn get_snapshot_diff(user_dir: String, snapshot_id: String) -> Vec<DiffItem> {
    compare_diff(&user_dir, &snapshot_id)
}

#[tauri::command]
fn create_manual_backup(user_dir: String, note: Option<String>) -> Result<String, String> {
    create_snapshot(&user_dir, note.as_deref())
}

#[tauri::command]
fn open_in_explorer(path: String) -> Result<(), String> {
    let p = std::path::Path::new(&path);
    if !p.exists() {
        return Err(format!("路径不存在: {}", path));
    }

    #[cfg(target_os = "windows")]
    {
        if p.is_file() {
            std::process::Command::new("explorer")
                .arg(format!("/select,{}", path))
                .spawn()
                .map_err(|e| format!("打开资源管理器失败: {}", e))?;
        } else {
            std::process::Command::new("explorer")
                .arg(&path)
                .spawn()
                .map_err(|e| format!("打开资源管理器失败: {}", e))?;
        }
    }

    #[cfg(target_os = "macos")]
    {
        if p.is_file() {
            std::process::Command::new("open")
                .args(["-R", &path])
                .spawn()
                .map_err(|e| format!("打开 Finder 失败: {}", e))?;
        } else {
            std::process::Command::new("open")
                .arg(&path)
                .spawn()
                .map_err(|e| format!("打开 Finder 失败: {}", e))?;
        }
    }

    #[cfg(target_os = "linux")]
    {
        let target = if p.is_file() {
            p.parent().unwrap_or(p)
        } else {
            p
        };
        std::process::Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| format!("打开文件管理器失败: {}", e))?;
    }

    Ok(())
}

#[tauri::command]
fn open_file_in_editor(path: String) -> Result<(), String> {
    let p = std::path::Path::new(&path);
    if !p.exists() {
        return Err(format!("文件不存在: {}", path));
    }

    #[cfg(target_os = "windows")]
    {
        let mut cmd = std::process::Command::new("cmd");
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW: 避免黑色 cmd 窗口闪烁
        cmd.args(["/C", "start", "", &path])
            .spawn()
            .map_err(|e| format!("启动系统编辑器失败: {}", e))?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-t", &path])
            .spawn()
            .map_err(|e| format!("启动系统文本编辑器失败: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        // 优先尝试 xdg-open
        let xdg_res = std::process::Command::new("xdg-open").arg(&path).spawn();
        if xdg_res.is_err() {
            // 回退尝试 Linux 桌面常见图形文本编辑器 (KDE Kate/KWrite, GNOME Text Editor/GEdit, XFCE Mousepad 等)
            let editors = ["kate", "gedit", "gnome-text-editor", "kwrite", "mousepad", "xed", "leafpad"];
            let mut launched = false;
            for ed in &editors {
                if std::process::Command::new(ed).arg(&path).spawn().is_ok() {
                    launched = true;
                    break;
                }
            }
            if !launched {
                return Err("无法打开系统文本编辑器，未找到 xdg-open 或可用图形编辑器".to_string());
            }
        }
    }

    Ok(())
}

#[tauri::command]
fn open_backups_folder(user_dir: String) -> Result<(), String> {
    let backups_dir = backup::get_backups_dir(&user_dir);
    if !backups_dir.exists() {
        let _ = std::fs::create_dir_all(&backups_dir);
    }

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(backups_dir.to_string_lossy().to_string())
            .spawn()
            .map_err(|e| format!("打开备份目录失败: {}", e))?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&backups_dir)
            .spawn()
            .map_err(|e| format!("打开备份目录失败: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&backups_dir)
            .spawn()
            .map_err(|e| format!("打开备份目录失败: {}", e))?;
    }

    Ok(())
}

#[tauri::command]
fn get_installed_dicts(user_dir: String) -> Vec<patcher::DictFileInfo> {
    patcher::scan_installed_dicts(&user_dir)
}

#[tauri::command]
fn get_system_fonts() -> Vec<String> {
    patcher::enumerate_system_fonts()
}

#[tauri::command]
fn get_schema_features(user_dir: String, schema_id: String) -> Vec<patcher::SchemeFeatureItem> {
    patcher::detect_schema_features(&user_dir, &schema_id)
}

#[tauri::command]
fn get_schema_dict_mounts(user_dir: String, schema_id: String) -> patcher::SchemaDictMountsInfo {
    patcher::detect_schema_dict_mounts(&user_dir, &schema_id)
}

#[tauri::command]
fn toggle_dict_mount_table(user_dir: String, schema_id: String, table_name: String, enabled: bool) -> Result<patcher::SchemaDictMountsInfo, String> {
    patcher::toggle_dict_mount_table(&user_dir, &schema_id, &table_name, enabled)
}

#[tauri::command]
fn get_schema_state_config(user_dir: String, schema_id: String) -> patcher::SchemaStateConfig {
    patcher::get_schema_toggles_and_fuzzy(&user_dir, &schema_id)
}

#[tauri::command]
fn get_sync_config(user_dir: String) -> RimeSyncConfig {
    read_installation_sync_config(&user_dir)
}

#[tauri::command]
fn save_sync_config(user_dir: String, config: RimeSyncConfig) -> Result<(), String> {
    save_installation_sync_config(&user_dir, &config)
}

#[tauri::command]
async fn trigger_rime_sync(deployer_path: Option<String>) -> DeployResult {
    tauri::async_runtime::spawn_blocking(move || {
        run_rime_sync(deployer_path)
    }).await.unwrap_or_else(|e| DeployResult {
        success: false,
        message: format!("同步任务调度异常: {}", e),
        deployer_used: String::new(),
    })
}

#[tauri::command]
fn pick_sync_folder() -> Result<Option<String>, String> {
    sync::pick_sync_folder()
}

#[tauri::command]
fn get_default_preset_schemes(user_dir: String) -> Vec<patcher::ColorSchemeItem> {
    patcher::load_preset_color_schemes(&user_dir)
}

#[tauri::command]
fn import_custom_dict(user_dir: String) -> Result<Option<patcher::CustomDictItem>, String> {
    patcher::import_dict_file_dialog(&user_dir)
}

#[tauri::command]
fn create_empty_custom_dict(user_dir: String, name: String) -> Result<patcher::CustomDictItem, String> {
    patcher::create_empty_dict(&user_dir, &name)
}

#[tauri::command]
fn delete_custom_dict(user_dir: String, file_name: String) -> Result<(), String> {
    patcher::delete_custom_dict_file(&user_dir, &file_name)
}

#[tauri::command]
fn parse_color_scheme_yaml(yaml_str: String) -> Result<patcher::ColorSchemeItem, String> {
    patcher::parse_color_scheme_yaml(&yaml_str)
}

#[tauri::command]
fn get_schema_store_catalog(user_dir: String) -> Vec<schema_store::SchemaStoreItem> {
    let actual_dir = if user_dir.trim().is_empty() {
        inspect_environment().rime_user_dir
    } else {
        user_dir
    };
    schema_store::get_catalog_with_local_state(&actual_dir)
}

#[tauri::command]
async fn check_schema_store_updates(
    user_dir: String,
    selected_variants: Option<std::collections::HashMap<String, String>>,
    only_item_id: Option<String>,
) -> Result<Vec<schema_store::SchemaStoreItem>, String> {
    let actual_dir = if user_dir.trim().is_empty() {
        inspect_environment().rime_user_dir
    } else {
        user_dir
    };
    schema_store::check_all_updates(&actual_dir, selected_variants, only_item_id).await
}

#[tauri::command]
async fn install_or_update_schema(
    app: tauri::AppHandle,
    user_dir: String,
    item_id: String,
    variant_id: Option<String>,
    mirror_prefix: Option<String>,
    auto_deploy: bool,
    clean_others: Option<bool>,
) -> Result<schema_store::SchemaInstallResult, String> {
    let actual_dir = if user_dir.trim().is_empty() {
        inspect_environment().rime_user_dir
    } else {
        user_dir
    };
    schema_store::install_or_update(
        &app,
        &actual_dir,
        &item_id,
        variant_id,
        mirror_prefix,
        auto_deploy,
        clean_others.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn uninstall_schema_store_item(
    user_dir: String,
    item_id: String,
    auto_deploy: bool,
) -> Result<schema_store::SchemaUninstallResult, String> {
    let actual_dir = if user_dir.trim().is_empty() {
        inspect_environment().rime_user_dir
    } else {
        user_dir
    };
    schema_store::uninstall_schema(&actual_dir, &item_id, auto_deploy).await
}

use tauri::Manager;

fn resolve_actual_user_dir(user_dir: Option<&str>) -> Result<String, String> {
    if let Some(d) = user_dir {
        if !d.trim().is_empty() {
            return Ok(d.trim().to_string());
        }
    }
    let (_, detected_user_dir, _) = detector::detect_weasel_paths();
    if let Some(d) = detected_user_dir {
        return Ok(d);
    }
    #[cfg(windows)]
    {
        let appdata = std::env::var("APPDATA").map_err(|_| "无法定位 Rime 用户目录或 APPDATA".to_string())?;
        Ok(std::path::PathBuf::from(appdata).join("Rime").to_string_lossy().to_string())
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").map_err(|_| "无法定位用户 HOME 目录".to_string())?;
        Ok(std::path::PathBuf::from(home).join("Library/Rime").to_string_lossy().to_string())
    }
    #[cfg(target_os = "linux")]
    {
        let home = std::env::var("HOME").map_err(|_| "无法定位用户 HOME 目录".to_string())?;
        let candidates = [
            std::path::PathBuf::from(&home).join(".local/share/fcitx5/rime"),
            std::path::PathBuf::from(&home).join(".config/fcitx5/rime"),
            std::path::PathBuf::from(&home).join(".config/ibus/rime"),
        ];
        let p = candidates.into_iter().find(|p| p.exists()).unwrap_or_else(|| {
            std::path::PathBuf::from(home).join(".local/share/fcitx5/rime")
        });
        Ok(p.to_string_lossy().to_string())
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        Err("未知系统平台，无法定位 Rime 用户目录".to_string())
    }
}

#[derive(serde::Serialize)]
pub struct TypingStatsDay {
    pub date: String,
    pub chars: u64,
}

#[derive(serde::Serialize)]
pub struct TypingStatsStatus {
    pub enabled: bool,
    pub lua_installed: bool,
    pub data_exists: bool,
    pub total_chars: u64,
    pub file_path: String,
}

/// 读取输入法侧 `input_stats.lua` 写入的每日字数统计（只含日期与字数）。
#[tauri::command]
async fn read_typing_stats(user_dir: Option<String>) -> Result<Vec<TypingStatsDay>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let actual_dir = resolve_actual_user_dir(user_dir.as_deref())?;
        let path = std::path::Path::new(&actual_dir).join("typing_stats.jsonl");
        if !path.exists() {
            return Ok(Vec::new());
        }
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("读取 typing_stats.jsonl 失败: {e}"))?;

        let mut daily: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let Some(date) = value.get("date").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(chars) = value.get("chars").and_then(|v| v.as_u64()) else {
                continue;
            };
            *daily.entry(date.to_string()).or_insert(0) += chars;
        }

        Ok(daily
            .into_iter()
            .map(|(date, chars)| TypingStatsDay { date, chars })
            .collect())
    })
    .await
    .map_err(|e| format!("异步执行读取打字统计失败: {e}"))?
}

/// 查询打字统计模块的启用与数据状态
#[tauri::command]
async fn get_typing_stats_status(user_dir: Option<String>) -> Result<TypingStatsStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let actual_dir = resolve_actual_user_dir(user_dir.as_deref())?;
        let u_path = std::path::Path::new(&actual_dir);
        let lua_file = u_path.join("lua").join("input_stats.lua");
        let lua_installed = lua_file.exists();

        let stats_file = u_path.join("typing_stats.jsonl");
        let data_exists = stats_file.exists();

        let mut total_chars: u64 = 0;
        if data_exists {
            if let Ok(content) = std::fs::read_to_string(&stats_file) {
                for line in content.lines() {
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(line.trim()) {
                        if let Some(chars) = value.get("chars").and_then(|v| v.as_u64()) {
                            total_chars += chars;
                        }
                    }
                }
            }
        }

        // 轻量直接检测打字统计是否在补丁中挂载，避免阻塞主线程运行庞大的 load_unified_config
        let mut stats_patch_detected = false;
        let check_files = [
            "rime_ice.custom.yaml",
            "rime_frost.custom.yaml",
            "rime_mint.custom.yaml",
            "wanxiang.custom.yaml",
            "default.custom.yaml",
            "luna_pinyin.custom.yaml",
        ];
        for fname in &check_files {
            if let Ok(c) = std::fs::read_to_string(u_path.join(fname)) {
                if c.contains("lua_filter@*input_stats") {
                    stats_patch_detected = true;
                    break;
                }
            }
        }
        if !stats_patch_detected {
            if let Ok(entries) = std::fs::read_dir(u_path) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                        if name.ends_with(".custom.yaml") {
                            if let Ok(c) = std::fs::read_to_string(&p) {
                                if c.contains("lua_filter@*input_stats") {
                                    stats_patch_detected = true;
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        let enabled = lua_installed && stats_patch_detected;

        Ok(TypingStatsStatus {
            enabled,
            lua_installed,
            data_exists,
            total_chars,
            file_path: stats_file.to_string_lossy().to_string(),
        })
    })
    .await
    .map_err(|e| format!("异步执行查询打字统计状态失败: {e}"))?
}

/// 一键开启或停用打字统计，自动维护 Lua 采集器与补丁，并静默重新部署
#[tauri::command]
async fn set_typing_stats_enabled(user_dir: Option<String>, enabled: bool) -> Result<DeployResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let actual_dir = resolve_actual_user_dir(user_dir.as_deref())?;

        // 1. 读取当前统一配置并修改开关
        let mut config = patcher::load_unified_config(&actual_dir);
        config.rime_ice_toggles.enable_typing_stats = enabled;

        // 2. 自动写入备份快照
        let _ = backup::create_snapshot(
            &actual_dir,
            Some(if enabled { "enable_typing_stats" } else { "disable_typing_stats" }),
        );

        // 3. 保存补丁并同步 Lua 文件
        patcher::save_unified_config(&actual_dir, config)?;

        // 4. 自动触发重新部署使之立即生效
        let res = deployer::trigger_deploy(None);
        Ok(res)
    })
    .await
    .map_err(|e| format!("调度打字统计切换任务失败: {e}"))?
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_notes: String,
    pub release_url: String,
    pub published_at: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size: Option<u64>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct UpdateDownloadProgress {
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
    pub message: String,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct UpdateInstallResult {
    pub auto_restarting: bool,
    pub saved_path: String,
    pub message: String,
}

fn select_release_asset_for_platform(
    assets: &[serde_json::Value],
    latest_version: &str,
) -> (Option<String>, Option<String>, Option<u64>) {
    let items: Vec<(String, String, u64)> = assets
        .iter()
        .filter_map(|a| {
            let name = a.get("name")?.as_str()?.to_string();
            let url = a.get("browser_download_url")?.as_str()?.to_string();
            let size = a.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
            Some((name, url, size))
        })
        .collect();

    let pick = |pred: &dyn Fn(&str) -> bool| -> Option<(String, String, u64)> {
        items.iter().find(|(name, _, _)| pred(name)).cloned()
    };

    #[cfg(target_os = "windows")]
    let chosen = pick(&|n| n.eq_ignore_ascii_case("RimeTune.exe"))
        .or_else(|| pick(&|n| n.to_ascii_lowercase().ends_with(".exe")))
        .or_else(|| pick(&|n| n.to_ascii_lowercase().contains("windows") && n.to_ascii_lowercase().ends_with(".zip")));

    #[cfg(target_os = "macos")]
    let chosen = pick(&|n| n.to_ascii_lowercase().contains("universal") && n.to_ascii_lowercase().ends_with(".dmg"))
        .or_else(|| pick(&|n| n.to_ascii_lowercase().ends_with(".dmg")));

    #[cfg(target_os = "linux")]
    let chosen = {
        let is_arm = std::env::consts::ARCH == "aarch64";
        let is_appimage = std::env::var("APPIMAGE").is_ok();
        let is_rpm = std::path::Path::new("/etc/redhat-release").exists();
        let arch_matches = |n: &str| -> bool {
            let low = n.to_ascii_lowercase();
            if is_arm {
                low.contains("aarch64") || low.contains("arm64")
            } else {
                low.contains("amd64") || low.contains("x86_64") || (!low.contains("aarch64") && !low.contains("arm64"))
            }
        };
        if is_appimage {
            pick(&|n| n.ends_with(".AppImage") && arch_matches(n))
                .or_else(|| pick(&|n| n.ends_with(".deb") && arch_matches(n)))
        } else if is_rpm {
            pick(&|n| n.ends_with(".rpm") && arch_matches(n))
                .or_else(|| pick(&|n| n.ends_with(".AppImage") && arch_matches(n)))
        } else {
            pick(&|n| n.ends_with(".deb") && arch_matches(n))
                .or_else(|| pick(&|n| n.ends_with(".AppImage") && arch_matches(n)))
        }
    };

    if let Some((name, url, size)) = chosen {
        return (Some(url), Some(name), if size > 0 { Some(size) } else { None });
    }

    // API 403 限流回退时按固定命名规则推导下载链接
    let tag = format!("v{}", latest_version.trim_start_matches(['v', 'V']));
    #[cfg(target_os = "windows")]
    {
        let name = "RimeTune.exe".to_string();
        let url = format!("https://github.com/harry10086/RimeTune/releases/download/{}/{}", tag, name);
        return (Some(url), Some(name), None);
    }
    #[cfg(target_os = "macos")]
    {
        let ver = latest_version.trim_start_matches(['v', 'V']);
        let name = format!("RimeTune_{}_universal.dmg", ver);
        let url = format!("https://github.com/harry10086/RimeTune/releases/download/{}/{}", tag, name);
        return (Some(url), Some(name), None);
    }
    #[cfg(target_os = "linux")]
    {
        let _ = tag;
        (None, None, None)
    }
}

fn is_newer_version(current: &str, latest: &str) -> bool {
    let parse_ver = |v: &str| -> Vec<u32> {
        v.trim()
            .trim_start_matches(['v', 'V'])
            .split('.')
            .filter_map(|s| {
                s.split(|c: char| !c.is_ascii_digit())
                    .next()
                    .and_then(|n| n.parse::<u32>().ok())
            })
            .collect()
    };

    let curr_parts = parse_ver(current);
    let latest_parts = parse_ver(latest);

    for i in 0..latest_parts.len().max(curr_parts.len()) {
        let l = latest_parts.get(i).copied().unwrap_or(0);
        let c = curr_parts.get(i).copied().unwrap_or(0);
        if l > c {
            return true;
        } else if l < c {
            return false;
        }
    }
    false
}

#[tauri::command]
async fn check_for_updates() -> Result<UpdateCheckResult, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let api_url = "https://api.github.com/repos/harry10086/RimeTune/releases/latest";
    let web_latest_url = "https://github.com/harry10086/RimeTune/releases/latest";

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .user_agent(format!("RimeTune/{}", current_version))
        .build()
        .map_err(|e| format!("初始化网络客户端失败: {}", e))?;

    let api_err: String = match client
        .get(api_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            if let Ok(json_val) = resp.json::<serde_json::Value>().await {
                let tag_name = json_val
                    .get("tag_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();

                if !tag_name.is_empty() {
                    let latest_version = tag_name.trim_start_matches(['v', 'V']).to_string();
                    let release_url = json_val
                        .get("html_url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("https://github.com/harry10086/RimeTune/releases")
                        .to_string();
                    let release_notes = json_val
                        .get("body")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let published_at = json_val
                        .get("published_at")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();

                    let has_update = is_newer_version(&current_version, &latest_version);
                    let assets = json_val
                        .get("assets")
                        .and_then(|v| v.as_array())
                        .map(|a| a.as_slice())
                        .unwrap_or(&[]);
                    let (download_url, asset_name, asset_size) =
                        select_release_asset_for_platform(assets, &latest_version);
                    return Ok(UpdateCheckResult {
                        current_version,
                        latest_version,
                        has_update,
                        release_notes,
                        release_url,
                        published_at,
                        download_url,
                        asset_name,
                        asset_size,
                    });
                }
            }
            "解析 GitHub Release 响应失败".to_string()
        }
        Ok(resp) => {
            let status = resp.status().as_u16();
            if status == 403 || status == 429 {
                format!("GitHub API 触发限流 (HTTP {})，请稍后重试或直接打开 Releases 页面", status)
            } else {
                format!("GitHub 返回 HTTP {}，请稍后重试", status)
            }
        }
        Err(e) => format!("无法连接至 GitHub Releases 服务，请确认网络连接或系统代理设置 ({})", e),
    };

    // 2. 回退方案：当 GitHub API 触发匿名限流 (403/429) 时，通过 releases/latest 重定向解析最新版本号
    let web_resp = client
        .get(web_latest_url)
        .send()
        .await
        .map_err(|_| api_err.clone())?;

    let final_url = web_resp.url().as_str().to_string();
    if let Some((_, tag_part)) = final_url.split_once("/releases/tag/") {
        let tag_name = tag_part.split(['?', '#', '/']).next().unwrap_or("").trim();
        if !tag_name.is_empty() {
            let latest_version = tag_name.trim_start_matches(['v', 'V']).to_string();
            let has_update = is_newer_version(&current_version, &latest_version);
            let (download_url, asset_name, asset_size) =
                select_release_asset_for_platform(&[], &latest_version);
            return Ok(UpdateCheckResult {
                current_version,
                latest_version,
                has_update,
                release_notes: String::new(),
                release_url: final_url,
                published_at: String::new(),
                download_url,
                asset_name,
                asset_size,
            });
        }
    }

    Err(api_err)
}

#[tauri::command]
async fn download_and_install_update(
    app: tauri::AppHandle,
    download_url: String,
    asset_name: String,
    latest_version: String,
) -> Result<UpdateInstallResult, String> {
    use futures_util::StreamExt;
    use std::io::Write;
    use tauri::{Emitter, Manager};

    let emit_progress = |stage: &str, downloaded: u64, total: u64, message: String| {
        let percent = if total > 0 {
            ((downloaded.saturating_mul(100)) / total).min(100) as u8
        } else {
            0
        };
        let _ = app.emit(
            "update-download-progress",
            UpdateDownloadProgress {
                stage: stage.to_string(),
                downloaded_bytes: downloaded,
                total_bytes: total,
                percent,
                message,
            },
        );
    };

    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(300))
        .user_agent(format!("RimeTune/{}", current_version))
        .build()
        .map_err(|e| format!("初始化下载客户端失败: {}", e))?;

    // 支持 GitHub 直连与国内镜像自动回退
    let candidate_urls = vec![
        ("GitHub 直连", download_url.clone()),
        ("镜像加速 1", format!("https://ghfast.top/{}", download_url)),
        ("镜像加速 2", format!("https://gh-proxy.com/{}", download_url)),
    ];

    // 确定临时下载目标路径
    let temp_download_dir = std::env::temp_dir().join("rimetune_update");
    let _ = std::fs::create_dir_all(&temp_download_dir);
    let safe_name = std::path::Path::new(&asset_name)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("RimeTune_update.bin");
    let temp_file_path = temp_download_dir.join(format!("{}.part", safe_name));

    let mut download_ok = false;
    let mut last_err = String::from("下载失败");

    for (label, url) in &candidate_urls {
        emit_progress(
            "downloading",
            0,
            0,
            format!("正在通过 {} 连接下载 {}...", label, safe_name),
        );

        let resp = match client.get(url).send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                last_err = format!("{} 返回 HTTP {}", label, r.status());
                continue;
            }
            Err(e) => {
                last_err = format!("{} 连接失败: {}", label, e);
                continue;
            }
        };

        let total = resp.content_length().unwrap_or(0);
        let mut file = std::fs::File::create(&temp_file_path)
            .map_err(|e| format!("创建临时下载文件失败: {}", e))?;
        let mut stream = resp.bytes_stream();
        let mut downloaded: u64 = 0;
        let mut last_emit = std::time::Instant::now();
        let mut stream_failed = false;

        while let Some(chunk) = stream.next().await {
            match chunk {
                Ok(bytes) => {
                    if let Err(e) = file.write_all(&bytes) {
                        last_err = format!("写入临时文件失败: {}", e);
                        stream_failed = true;
                        break;
                    }
                    downloaded += bytes.len() as u64;
                    if last_emit.elapsed() >= std::time::Duration::from_millis(80) || (total > 0 && downloaded >= total) {
                        let mb_done = downloaded as f64 / (1024.0 * 1024.0);
                        let msg = if total > 0 {
                            let mb_total = total as f64 / (1024.0 * 1024.0);
                            format!("正在下载 {} ({:.1} MB / {:.1} MB)...", safe_name, mb_done, mb_total)
                        } else {
                            format!("正在下载 {} ({:.1} MB)...", safe_name, mb_done)
                        };
                        emit_progress("downloading", downloaded, total, msg);
                        last_emit = std::time::Instant::now();
                    }
                }
                Err(e) => {
                    last_err = format!("{} 下载中断: {}", label, e);
                    stream_failed = true;
                    break;
                }
            }
        }

        let _ = file.flush();
        drop(file);

        // 校验文件大小 > 500KB，防止下载到错误页面覆盖主程序
        if !stream_failed && downloaded > 500 * 1024 {
            download_ok = true;
            emit_progress("installing", downloaded, downloaded, "下载完成，正在准备更新安装...".to_string());
            break;
        } else if !stream_failed {
            last_err = format!("{} 下载的文件异常过小 ({} bytes)", label, downloaded);
        }
    }

    if !download_ok {
        let _ = std::fs::remove_file(&temp_file_path);
        return Err(format!("自动下载更新失败（{}），请尝试点击「GitHub 页面」手动下载", last_err));
    }

    // 平台原生安装与自动重启
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        let current_exe = std::env::current_exe()
            .map_err(|e| format!("无法获取当前程序路径: {}", e))?;
        let new_exe = current_exe.with_extension("exe.new");

        // 尝试将新版本移动到当前 exe 同目录；若无写权限则放到下载目录并打开文件夹
        if std::fs::copy(&temp_file_path, &new_exe).is_ok() {
            let _ = std::fs::remove_file(&temp_file_path);
            let pid = std::process::id();
            let backup_exe = current_exe.with_extension("exe.old");
            let ps_quote = |s: &str| format!("'{}'", s.replace('\'', "''"));
            let cur_q = ps_quote(&current_exe.to_string_lossy());
            let new_q = ps_quote(&new_exe.to_string_lossy());
            let bak_q = ps_quote(&backup_exe.to_string_lossy());
            let log_q = ps_quote(&std::env::temp_dir().join("rimetune_updater.log").to_string_lossy());
            let script_path = std::env::temp_dir().join(format!("rimetune_self_update_{}.ps1", pid));
            let script_content = format!(
                "$ErrorActionPreference = 'Stop'\r\n\
                 $targetPid = {pid}\r\n\
                 $cur = {cur_q}\r\n\
                 $new = {new_q}\r\n\
                 $bak = {bak_q}\r\n\
                 $log = {log_q}\r\n\
                 function Write-Log($msg) {{\r\n\
                   try {{ Add-Content -Path $log -Value ('[' + (Get-Date -Format 'yyyy-MM-dd HH:mm:ss') + '] ' + $msg) -Encoding UTF8 }} catch {{}}\r\n\
                 }}\r\n\
                 Write-Log \"Start self-update pid=$targetPid cur=$cur\"\r\n\
                 try {{ Wait-Process -Id $targetPid -Timeout 25 -ErrorAction SilentlyContinue }} catch {{}}\r\n\
                 Start-Sleep -Milliseconds 700\r\n\
                 if (-not (Test-Path -LiteralPath $new)) {{\r\n\
                   Write-Log \"ERROR: new exe missing: $new\"\r\n\
                   exit 1\r\n\
                 }}\r\n\
                 $replaced = $false\r\n\
                 for ($i = 1; $i -le 30; $i++) {{\r\n\
                   try {{\r\n\
                     if (Test-Path -LiteralPath $bak) {{ Remove-Item -LiteralPath $bak -Force -ErrorAction SilentlyContinue }}\r\n\
                     Move-Item -LiteralPath $cur -Destination $bak -Force\r\n\
                     try {{\r\n\
                       Move-Item -LiteralPath $new -Destination $cur -Force\r\n\
                       $replaced = $true\r\n\
                       Write-Log \"Replaced successfully on attempt $i\"\r\n\
                       break\r\n\
                     }} catch {{\r\n\
                       Write-Log \"Attempt $i second move failed, rolling back: $($_.Exception.Message)\"\r\n\
                       if ((Test-Path -LiteralPath $bak) -and (-not (Test-Path -LiteralPath $cur))) {{\r\n\
                         Move-Item -LiteralPath $bak -Destination $cur -Force -ErrorAction SilentlyContinue\r\n\
                       }}\r\n\
                       throw\r\n\
                     }}\r\n\
                   }} catch {{\r\n\
                     Write-Log \"Attempt $i failed: $($_.Exception.Message)\"\r\n\
                     Start-Sleep -Milliseconds 500\r\n\
                   }}\r\n\
                 }}\r\n\
                 if ($replaced) {{\r\n\
                   try {{\r\n\
                     $workDir = Split-Path -Parent $cur\r\n\
                     Start-Process -FilePath $cur -WorkingDirectory $workDir\r\n\
                     Write-Log \"Launched updated exe\"\r\n\
                   }} catch {{\r\n\
                     Write-Log \"ERROR launching exe: $($_.Exception.Message)\"\r\n\
                   }}\r\n\
                   Start-Sleep -Milliseconds 1500\r\n\
                   Remove-Item -LiteralPath $bak -Force -ErrorAction SilentlyContinue\r\n\
                 }} else {{\r\n\
                   Write-Log \"ERROR: failed to replace after 30 attempts\"\r\n\
                 }}\r\n\
                 Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue\r\n",
                pid = pid,
                cur_q = cur_q,
                new_q = new_q,
                bak_q = bak_q,
                log_q = log_q,
            );
            // 写入 UTF-8 BOM 以确保 Windows PowerShell 5.1 正确识别中文路径
            let mut script_bytes = vec![0xEF, 0xBB, 0xBF];
            script_bytes.extend_from_slice(script_content.as_bytes());
            std::fs::write(&script_path, script_bytes)
                .map_err(|e| format!("创建更新替换脚本失败: {}", e))?;

            let mut cmd = std::process::Command::new("powershell.exe");
            cmd.creation_flags(0x08000000 | 0x00000200); // CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP
            cmd.current_dir(std::env::temp_dir());
            cmd.args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-File",
                &script_path.to_string_lossy(),
            ]);
            cmd.spawn()
                .map_err(|e| format!("启动自动更新脚本失败: {}", e))?;

            emit_progress("restarting", 100, 100, format!("即将自动替换并重启至 v{}...", latest_version));
            let app_clone = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(450));
                app_clone.exit(0);
            });

            return Ok(UpdateInstallResult {
                auto_restarting: true,
                saved_path: current_exe.to_string_lossy().to_string(),
                message: format!("已下载 v{}，正在自动替换并重启 RimeTune...", latest_version),
            });
        } else {
            let fallback_dir = app.path().download_dir().unwrap_or_else(|_| std::env::temp_dir());
            let fallback_file = fallback_dir.join(format!("RimeTune_v{}.exe", latest_version));
            let _ = std::fs::rename(&temp_file_path, &fallback_file)
                .or_else(|_| std::fs::copy(&temp_file_path, &fallback_file).map(|_| ()));
            let _ = std::process::Command::new("explorer")
                .args(["/select,", &fallback_file.to_string_lossy()])
                .spawn();
            emit_progress("done", 100, 100, "当前目录无写权限，已下载至下载文件夹".to_string());
            return Ok(UpdateInstallResult {
                auto_restarting: false,
                saved_path: fallback_file.to_string_lossy().to_string(),
                message: format!("已下载至 {}，请手动替换当前程序", fallback_file.display()),
            });
        }
    }

    #[cfg(target_os = "macos")]
    {
        let downloads_dir = app.path().download_dir().unwrap_or_else(|_| std::env::temp_dir());
        let dmg_path = downloads_dir.join(safe_name);
        let _ = std::fs::remove_file(&dmg_path);
        std::fs::rename(&temp_file_path, &dmg_path)
            .or_else(|_| std::fs::copy(&temp_file_path, &dmg_path).map(|_| ()))
            .map_err(|e| format!("保存 macOS 安装包失败: {}", e))?;
        let _ = std::fs::remove_file(&temp_file_path);

        let current_exe = std::env::current_exe().unwrap_or_default();
        let in_applications = current_exe
            .to_string_lossy()
            .contains("/Applications/RimeTune.app/Contents/MacOS/");

        if in_applications {
            let pid = std::process::id();
            let mnt_dir = format!("/tmp/rimetune_mnt_{}", pid);
            let script = format!(
                "while kill -0 {pid} 2>/dev/null; do sleep 0.3; done; \
                 mkdir -p '{mnt}'; \
                 if hdiutil attach -nobrowse -quiet -mountpoint '{mnt}' '{dmg}'; then \
                   if [ -d '{mnt}/RimeTune.app' ]; then \
                     rm -rf /Applications/RimeTune.app && \
                     ditto '{mnt}/RimeTune.app' /Applications/RimeTune.app && \
                     xattr -cr /Applications/RimeTune.app 2>/dev/null || true; \
                   fi; \
                   hdiutil detach '{mnt}' -quiet 2>/dev/null || true; \
                   rmdir '{mnt}' 2>/dev/null || true; \
                   open -n /Applications/RimeTune.app; \
                 else \
                   open '{dmg}'; \
                 fi",
                pid = pid,
                mnt = mnt_dir,
                dmg = dmg_path.to_string_lossy().replace('\'', "'\\''"),
            );
            let _ = std::process::Command::new("/bin/sh")
                .args(["-c", &script])
                .spawn();

            emit_progress("restarting", 100, 100, format!("正在自动替换 /Applications/RimeTune.app 并重启至 v{}...", latest_version));
            let app_clone = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(450));
                app_clone.exit(0);
            });

            return Ok(UpdateInstallResult {
                auto_restarting: true,
                saved_path: dmg_path.to_string_lossy().to_string(),
                message: format!("已下载 v{}，正在自动安装并重启 RimeTune...", latest_version),
            });
        } else {
            let _ = std::process::Command::new("open").arg(&dmg_path).spawn();
            emit_progress("done", 100, 100, "已下载并自动打开 DMG 安装包".to_string());
            return Ok(UpdateInstallResult {
                auto_restarting: false,
                saved_path: dmg_path.to_string_lossy().to_string(),
                message: format!("已下载至 {} 并自动打开，请将 RimeTune 拖入 Applications 完成更新", dmg_path.display()),
            });
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(appimage_path) = std::env::var("APPIMAGE") {
            if safe_name.ends_with(".AppImage") {
                use std::os::unix::fs::PermissionsExt;
                let target_path = std::path::PathBuf::from(&appimage_path);
                let new_path = target_path.with_extension("AppImage.new");
                if std::fs::copy(&temp_file_path, &new_path).is_ok() {
                    let _ = std::fs::remove_file(&temp_file_path);
                    let _ = std::fs::set_permissions(&new_path, std::fs::Permissions::from_mode(0o755));
                    let pid = std::process::id();
                    let script = format!(
                        "while kill -0 {pid} 2>/dev/null; do sleep 0.3; done; \
                         mv -f '{new_p}' '{cur_p}' && chmod +x '{cur_p}' && nohup '{cur_p}' >/dev/null 2>&1 &",
                        pid = pid,
                        new_p = new_path.to_string_lossy().replace('\'', "'\\''"),
                        cur_p = target_path.to_string_lossy().replace('\'', "'\\''"),
                    );
                    let _ = std::process::Command::new("/bin/sh")
                        .args(["-c", &script])
                        .spawn();

                    emit_progress("restarting", 100, 100, format!("正在自动替换 AppImage 并重启至 v{}...", latest_version));
                    let app_clone = app.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(450));
                        app_clone.exit(0);
                    });

                    return Ok(UpdateInstallResult {
                        auto_restarting: true,
                        saved_path: target_path.to_string_lossy().to_string(),
                        message: format!("已下载 v{}，正在自动替换并重启 RimeTune...", latest_version),
                    });
                }
            }
        }

        let downloads_dir = app.path().download_dir().unwrap_or_else(|_| std::env::temp_dir());
        let dest_path = downloads_dir.join(safe_name);
        let _ = std::fs::remove_file(&dest_path);
        std::fs::rename(&temp_file_path, &dest_path)
            .or_else(|_| std::fs::copy(&temp_file_path, &dest_path).map(|_| ()))
            .map_err(|e| format!("保存安装包失败: {}", e))?;
        let _ = std::fs::remove_file(&temp_file_path);
        let _ = std::process::Command::new("xdg-open").arg(&downloads_dir).spawn();

        emit_progress("done", 100, 100, format!("已下载安装包至 {}", dest_path.display()));
        Ok(UpdateInstallResult {
            auto_restarting: false,
            saved_path: dest_path.to_string_lossy().to_string(),
            message: format!("已下载至 {}，请双击或使用包管理器安装更新", dest_path.display()),
        })
    }
}

#[cfg(target_os = "linux")]
fn ensure_linux_desktop_icon() {
    let home = std::env::var("HOME").unwrap_or_default();
    if home.is_empty() {
        return;
    }
    let home_path = std::path::Path::new(&home);
    let icon_dir = home_path.join(".local/share/icons/hicolor/128x128/apps");
    let _ = std::fs::create_dir_all(&icon_dir);

    let icon_bytes = include_bytes!("../icons/128x128.png");
    let icon_path1 = icon_dir.join("com.rimetune.desktop.png");
    let icon_path2 = icon_dir.join("rimetune.png");
    let _ = std::fs::write(&icon_path1, icon_bytes);
    let _ = std::fs::write(&icon_path2, icon_bytes);

    let apps_dir = home_path.join(".local/share/applications");
    let _ = std::fs::create_dir_all(&apps_dir);

    // 获取当前正在运行的实际二进制绝对路径
    let exe_path = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| format!("{}/桌面/RimeTune", home));

    let desktop_content = format!(
        "[Desktop Entry]\n\
         Name=RimeTune\n\
         GenericName=Rime Configuration Tool\n\
         Comment=中州韵配置中心\n\
         Exec=\"{}\" %U\n\
         Icon={}\n\
         Terminal=false\n\
         Type=Application\n\
         Categories=Utility;Settings;\n\
         StartupWMClass=rimetune\n\
         StartupNotify=true\n",
        exe_path,
        icon_path1.to_string_lossy()
    );

    let desktop_file1 = apps_dir.join("com.rimetune.desktop.desktop");
    let desktop_file2 = apps_dir.join("rimetune.desktop");
    let _ = std::fs::write(&desktop_file1, &desktop_content);
    let _ = std::fs::write(&desktop_file2, &desktop_content);
}

#[tauri::command]
fn get_system_applications() -> Vec<detector::SystemAppItem> {
    detector::detect_system_applications()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    ensure_linux_desktop_icon();

    #[cfg(target_os = "windows")]
    if let Ok(exe) = std::env::current_exe() {
        let old_path = exe.with_extension("exe.old");
        if old_path.exists() {
            let _ = std::fs::remove_file(old_path);
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                if let Some(icon) = app.default_window_icon() {
                    let _ = window.set_icon(icon.clone());
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_environment_status,
            get_full_config,
            save_config_and_deploy,
            trigger_weasel_deploy,
            get_custom_phrases,
            save_phrases,
            list_backup_snapshots,
            restore_backup_snapshot,
            get_snapshot_diff,
            create_manual_backup,
            open_in_explorer,
            open_file_in_editor,
            open_backups_folder,
            get_installed_dicts,
            get_system_fonts,
            get_schema_features,
            get_schema_dict_mounts,
            toggle_dict_mount_table,
            get_schema_state_config,
            get_sync_config,
            save_sync_config,
            trigger_rime_sync,
            pick_sync_folder,
            get_default_preset_schemes,
            import_custom_dict,
            create_empty_custom_dict,
            delete_custom_dict,
            parse_color_scheme_yaml,
            get_phrase_files_status,
            read_typing_stats,
            get_typing_stats_status,
            set_typing_stats_enabled,
            check_for_updates,
            download_and_install_update,
            install_linux_plugins,
            get_system_applications,
            get_schema_store_catalog,
            check_schema_store_updates,
            install_or_update_schema,
            uninstall_schema_store_item,
            validate_custom_lua_script,
            read_custom_lua_script,
            save_custom_lua_script,
            delete_custom_lua_script,
            export_config_bundle,
            import_config_bundle,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WeaselTune");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_environment_detection() {
        let env = inspect_environment();
        println!("Detected env: {:?}", env);
        assert!(!env.platform.is_empty());
        assert!(!env.active_schema_id.is_empty());
        assert!(!env.active_schema_name.is_empty());
    }

    #[test]
    fn test_config_load() {
        let env = inspect_environment();
        let config = load_unified_config(&env.rime_user_dir);
        assert!(!config.preset_schemes.is_empty());
        assert!(config.style.page_size >= 3);
        assert!(!config.schemas.is_empty());
    }

    #[test]
    fn test_custom_phrase_read() {
        let env = inspect_environment();
        let (phrases, _, active_file) = read_custom_phrases(&env.rime_user_dir, None, Some(&env.active_schema_id));
        println!("Custom phrases count: {}, active file: {}", phrases.len(), active_file);
        let statuses = phrases::list_phrase_files_info(&env.rime_user_dir, &env.active_schema_id);
        assert_eq!(statuses.len(), 2);
    }

    #[test]
    fn test_backup_and_diff() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_env");
        let _ = std::fs::create_dir_all(&temp_dir);
        let sample_file = temp_dir.join("weasel.custom.yaml");
        let _ = std::fs::write(&sample_file, "patch:\n  style/page_size: 5\n");

        let snap_id = create_snapshot(temp_dir.to_str().unwrap(), Some("unit_test")).unwrap();
        let snaps = list_snapshots(temp_dir.to_str().unwrap());
        assert!(!snaps.is_empty());

        let diffs = compare_diff(temp_dir.to_str().unwrap(), &snap_id);
        assert!(diffs.is_empty()); // 此时无差异

        // 改变文件后比较
        let _ = std::fs::write(&sample_file, "patch:\n  style/page_size: 7\n");
        let diffs_after = compare_diff(temp_dir.to_str().unwrap(), &snap_id);
        assert_eq!(diffs_after.len(), 1);

        // 回滚
        let restore_res = restore_snapshot(temp_dir.to_str().unwrap(), &snap_id);
        assert!(restore_res.is_ok());

        let restored_content = std::fs::read_to_string(&sample_file).unwrap();
        assert!(restored_content.contains("page_size: 5"));

        // 清理
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_color_hex_formatting() {
        use patcher::to_weasel_hex_formatted;
        // ABGR / BGR: #RRGGBB -> 0xBBGGRR
        // Red #FF0000 -> 0x0000ff
        assert_eq!(to_weasel_hex_formatted("#FF0000", Some("abgr")), "0x0000ff");
        // Blue #0000FF -> 0xff0000
        assert_eq!(to_weasel_hex_formatted("#0000FF", Some("abgr")), "0xff0000");
        // Cool breeze back color #FBFBFF -> 0xfffbfb
        assert_eq!(to_weasel_hex_formatted("#FBFBFF", Some("abgr")), "0xfffbfb");
        // RGBA: #FF0000 -> 0xff0000
        assert_eq!(to_weasel_hex_formatted("#FF0000", Some("rgba")), "0xff0000");
    }

    #[test]
    fn test_is_scheme_modified() {
        use patcher::{is_scheme_modified, get_builtin_schemes};
        let defaults = get_builtin_schemes();
        let mut cool_breeze = defaults.iter().find(|s| s.id == "cool_breeze").unwrap().clone();
        
        // 初始未修改
        assert!(!is_scheme_modified(&cool_breeze, &defaults));

        // 修改文字颜色
        cool_breeze.text_color = "#00FF00".to_string();
        assert!(is_scheme_modified(&cool_breeze, &defaults));
    }

    #[test]
    fn test_sync_config_read_write() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_sync");
        let _ = std::fs::create_dir_all(&temp_dir);
        let u_str = temp_dir.to_str().unwrap();

        let initial_cfg = read_installation_sync_config(u_str);
        assert_eq!(initial_cfg.installation_id, "");
        assert_eq!(initial_cfg.sync_dir, "");

        let new_cfg = RimeSyncConfig {
            installation_id: "PC-Work".to_string(),
            sync_dir: "D:\\RimeSync".to_string(),
        };
        assert!(save_installation_sync_config(u_str, &new_cfg).is_ok());

        let loaded = read_installation_sync_config(u_str);
        assert_eq!(loaded.installation_id, "PC-Work");
        assert_eq!(loaded.sync_dir, "D:\\RimeSync");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_custom_dict_lifecycle() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_custom_dict");
        let _ = std::fs::create_dir_all(&temp_dir);
        let u_str = temp_dir.to_str().unwrap();

        // 1. 新建词库
        let res = patcher::create_empty_dict(u_str, "medical_terms");
        assert!(res.is_ok());
        let item = res.unwrap();
        assert_eq!(item.file_name, "medical_terms.dict.yaml");
        assert_eq!(item.name, "custom_dicts/medical_terms");
        assert!(std::path::Path::new(&item.full_path).exists());

        // 2. 扫描词库
        let list = patcher::scan_custom_dicts(u_str);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].file_name, "medical_terms.dict.yaml");

        // 3. 删除词库
        let del_res = patcher::delete_custom_dict_file(u_str, "medical_terms.dict.yaml");
        assert!(del_res.is_ok());
        assert!(!std::path::Path::new(&item.full_path).exists());

        let list_after = patcher::scan_custom_dicts(u_str);
        assert!(list_after.is_empty());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_parse_color_scheme_yaml() {
        let yaml_sample = r#"
    name: "抹茶/matcha"
    author: "AIME"
    color_format: argb
    back_color: 0xF5F4F9F1
    border_color: 0x1F4D7C0F
    preedit_back_color: 0x00000000
    text_color: 0xFF4D7C0F
    hilited_text_color: 0xFF365314
    hilited_back_color: 0x1F65A30D
    candidate_text_color: 0xFF1A2E05
    comment_text_color: 0xFF84A36B
    label_color: 0xFF9CB88A
    hilited_candidate_back_color: 0xFF4D7C0F
    hilited_candidate_text_color: 0xFFF7FEE7
    hilited_comment_text_color: 0xFFD9F99D
    hilited_candidate_label_color: 0xFFD9F99D
"#;
        let res = patcher::parse_color_scheme_yaml(yaml_sample);
        assert!(res.is_ok(), "Failed to parse: {:?}", res.err());
        let scheme = res.unwrap();
        assert_eq!(scheme.id, "matcha");
        assert_eq!(scheme.name, "抹茶/matcha");
        assert_eq!(scheme.author, "AIME");
        assert_eq!(scheme.color_format.as_deref(), Some("argb"));
        assert_eq!(scheme.back_color, "#F4F9F1");
        assert_eq!(scheme.text_color, "#4D7C0F");
        assert_eq!(scheme.candidate_text_color, "#1A2E05");
        assert_eq!(scheme.hilited_text_color, "#365314");
        assert_eq!(scheme.hilited_candidate_text_color, Some("#F7FEE7".to_string()));
        assert_eq!(scheme.hilited_candidate_back_color, Some("#4D7C0F".to_string()));
        assert_eq!(scheme.hilited_comment_text_color, Some("#D9F99D".to_string()));

        // Test missing color fields defaulting to black and white
        let minimal_yaml = r#"
name: "极简白"
author: "Tester"
"#;
        let min_res = patcher::parse_color_scheme_yaml(minimal_yaml);
        assert!(min_res.is_ok());
        let min_scheme = min_res.unwrap();
        assert_eq!(min_scheme.back_color, "#FFFFFF");
        assert_eq!(min_scheme.text_color, "#000000");

        // Test invalid yaml syntax
        let invalid = "name: [unclosed list";
        assert!(patcher::parse_color_scheme_yaml(invalid).is_err());
    }

    #[test]
    fn test_yaml_escape_and_quote_issue_1() {
        use patcher::{yaml_escape_str, validate_yaml};

        // 薄荷拼音中的复杂作者字段（含双引号，复现 Issue #1）
        let raw_author = r#"Mintimate <"Mintimate's Blog">"#;
        let escaped = yaml_escape_str(raw_author);
        assert_eq!(escaped, r#"Mintimate <\"Mintimate's Blog\">"#);

        // 拼接为 YAML 补丁
        let yaml_snippet = format!(
            "patch:\n  \"preset_color_schemes/mint_light_green/author\": \"{}\"\n",
            escaped
        );

        // 校验 YAML 合法性
        let val_res = validate_yaml(&yaml_snippet, "weasel.custom.yaml");
        assert!(val_res.is_ok(), "YAML 验证失败: {:?}", val_res.err());

        // 解析并验证反序列化出的内容恢复为原始字符串
        let parsed: serde_yaml::Value = serde_yaml::from_str(&yaml_snippet).unwrap();
        let author_val = parsed
            .get("patch")
            .and_then(|p| p.get("preset_color_schemes/mint_light_green/author"))
            .and_then(|v| v.as_str())
            .unwrap();
        assert_eq!(author_val, raw_author);
    }

    #[test]
    fn test_typing_stats_toggle() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_stats_toggle");
        let _ = std::fs::remove_dir_all(&temp_dir);
        let _ = std::fs::create_dir_all(&temp_dir);
        let u_str = temp_dir.to_str().unwrap();

        // 模拟已存在方案文件
        std::fs::write(temp_dir.join("rime_ice.schema.yaml"), "schema:\n  schema_id: rime_ice\n").unwrap();

        // 1. 开启打字统计
        let mut config = patcher::load_unified_config(u_str);
        config.rime_ice_toggles.enable_typing_stats = true;
        let save_res = patcher::save_unified_config(u_str, config);
        assert!(save_res.is_ok());

        // 检查 lua 文件是否存在
        let lua_file = temp_dir.join("lua").join("input_stats.lua");
        assert!(lua_file.exists());

        // 检查 rime_ice.custom.yaml 是否挂载了 filter
        let custom_content = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        assert!(custom_content.contains("lua_filter@*input_stats"));

        // 2. 关闭打字统计
        let mut config_disabled = patcher::load_unified_config(u_str);
        assert!(config_disabled.rime_ice_toggles.enable_typing_stats);
        config_disabled.rime_ice_toggles.enable_typing_stats = false;
        let save_dis_res = patcher::save_unified_config(u_str, config_disabled);
        assert!(save_dis_res.is_ok());

        let custom_disabled_content = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        assert!(!custom_disabled_content.contains("lua_filter@*input_stats"));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_issue_3_wanxiang_lite_and_frost_save_verified() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_issue_3");
        let _ = std::fs::remove_dir_all(&temp_dir);
        let _ = std::fs::create_dir_all(&temp_dir);
        let u_str = temp_dir.to_str().unwrap();

        // 1. 模拟 wanxiang_lite.schema.yaml 和 default.custom.yaml
        let wanxiang_content = r#"schema:
  schema_id: wanxiang_lite
  name: 万象拼音·无词
switches:
  - name: ascii_mode
    reset: 0
  - name: ascii_punct
    reset: 0
  - name: full_shape
    reset: 0
  - options: [ zh_simp, zh_tw, zh_hk ]
    reset: 0
  - name: emoji
    reset: 0
  - name: super_tips
    reset: 0
"#;
        std::fs::write(temp_dir.join("wanxiang_lite.schema.yaml"), wanxiang_content).unwrap();
        std::fs::write(temp_dir.join("default.custom.yaml"), "patch:\n  schema_list:\n    - schema: wanxiang_lite\n").unwrap();

        // 2. 加载配置并修改万象拼音选项
        let mut config = patcher::load_unified_config(u_str);
        config.rime_ice_toggles.emoji = true;
        config.rime_ice_toggles.super_tips = true;
        config.rime_ice_toggles.traditionalization = true;
        config.rime_ice_toggles.enable_grammar = true;
        config.fuzzy_pinyin.ian_iang = true;

        // 3. 保存配置
        let save_res = patcher::save_unified_config(u_str, config);
        assert!(save_res.is_ok(), "save_unified_config failed: {:?}", save_res);

        // 4. 验证生成的 custom.yaml 不含重复 key，并能再次被 load_unified_config 成功加载
        let custom_file = temp_dir.join("wanxiang_lite.custom.yaml");
        assert!(custom_file.exists());
        let custom_content = std::fs::read_to_string(&custom_file).unwrap();
        println!("wanxiang_lite.custom.yaml content:\n{}", custom_content);

        let reloaded = patcher::load_unified_config(u_str);
        assert!(reloaded.rime_ice_toggles.emoji, "emoji should be true");
        assert!(reloaded.rime_ice_toggles.super_tips, "super_tips should be true");
        assert!(reloaded.rime_ice_toggles.traditionalization, "traditionalization should be true");
        assert!(reloaded.fuzzy_pinyin.ian_iang, "ian_iang should be true");
        assert!(reloaded.rime_ice_toggles.enable_grammar, "enable_grammar should be true");

        // 5. 验证 rime_frost 的语法模型（Octagram）保存与加载
        let frost_dir = std::env::temp_dir().join("weaseltune_test_issue_3_frost");
        let _ = std::fs::remove_dir_all(&frost_dir);
        let _ = std::fs::create_dir_all(&frost_dir);
        let f_str = frost_dir.to_str().unwrap();

        std::fs::write(frost_dir.join("rime_frost.schema.yaml"), "schema:\n  schema_id: rime_frost\n").unwrap();
        std::fs::write(frost_dir.join("default.custom.yaml"), "patch:\n  schema_list:\n    - schema: rime_frost\n").unwrap();

        let mut frost_cfg = patcher::load_unified_config(f_str);
        frost_cfg.rime_ice_toggles.enable_grammar = true;
        let frost_save = patcher::save_unified_config(f_str, frost_cfg);
        assert!(frost_save.is_ok());

        let frost_custom = std::fs::read_to_string(frost_dir.join("rime_frost.custom.yaml")).unwrap();
        assert!(frost_custom.contains(r#""grammar/language": "zh-hans-t-essay-bgw""#));

        let frost_reloaded = patcher::load_unified_config(f_str);
        assert!(frost_reloaded.rime_ice_toggles.enable_grammar, "rime_frost enable_grammar should reload as true");

        let _ = std::fs::remove_dir_all(&temp_dir);
        let _ = std::fs::remove_dir_all(&frost_dir);
    }

    #[test]
    fn test_schema_switches_spelling_hints_and_key_bindings() {
        let temp_dir = std::env::temp_dir().join("rimetune_test_switches_keys");
        let _ = std::fs::remove_dir_all(&temp_dir);
        let _ = std::fs::create_dir_all(&temp_dir);
        let u_str = temp_dir.to_str().unwrap();

        let luna_content = r#"
schema:
  schema_id: luna_pinyin_simp
  name: 朙月拼音·简化字
switches:
  - name: ascii_mode
    reset: 0
    states: ["中文", "西文"]
  - name: full_shape
    states: ["半角", "全角"]
  - name: zh_simp
    reset: 1
    states: ["漢字", "汉字"]
  - name: ascii_punct
    states: ["，。", "，．"]
"#;
        std::fs::write(temp_dir.join("luna_pinyin_simp.schema.yaml"), luna_content).unwrap();

        let mut config = patcher::load_unified_config(u_str);
        config.schemas = vec![
            patcher::SchemaItem {
                id: "luna_pinyin_simp".to_string(),
                name: "朙月拼音·简化字".to_string(),
                enabled: true,
                description: "通用全拼方案".to_string(),
                file_path: temp_dir.join("luna_pinyin_simp.schema.yaml").to_string_lossy().to_string(),
            }
        ];
        config.rime_ice_toggles.spelling_hints = true;
        config.rime_ice_toggles.traditionalization = false; // 用户要简体，zh_simp 应为 1
        config.rime_ice_toggles.full_shape = true;
        config.rime_ice_toggles.ascii_punct = true;
        config.key_bindings.page_up_down_keys = vec!["comma_period".to_string(), "minus_equal".to_string()];

        let res = patcher::save_unified_config(u_str, config);
        assert!(res.is_ok(), "save_unified_config failed: {:?}", res);

        // 1. 验证 default.custom.yaml 含有 page_up_down_keys 且不含 switches/@name
        let def_custom = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        assert!(!def_custom.contains("@name"), "default.custom.yaml must not contain invalid @name switches");
        assert!(def_custom.contains("Page_Up"), "default.custom.yaml must contain global Page_Up bindings");
        assert!(def_custom.contains("comma"), "default.custom.yaml must contain comma paging key");

        // 2. 验证 luna_pinyin_simp.custom.yaml
        let luna_custom = std::fs::read_to_string(temp_dir.join("luna_pinyin_simp.custom.yaml")).unwrap();
        assert!(luna_custom.contains(r#""translator/spelling_hints": 8"#), "luna_custom must contain spelling_hints: 8");
        assert!(luna_custom.contains(r#""switches/@1/reset": 1"#), "full_shape reset should be 1");
        assert!(luna_custom.contains(r#""switches/@2/reset": 1"#), "zh_simp reset should be 1 for simplified Chinese");
        assert!(luna_custom.contains(r#""switches/@3/reset": 1"#), "ascii_punct reset should be 1");

        // 3. 验证 user.yaml 状态写入与读取
        let user_yaml = std::fs::read_to_string(temp_dir.join("user.yaml")).unwrap();
        assert!(user_yaml.contains("full_shape: true"));
        assert!(user_yaml.contains("ascii_punct: true"));
        assert!(user_yaml.contains("zh_simp: true"));
        assert!(user_yaml.contains("traditionalization: false"));
        assert!(user_yaml.contains("previously_selected_schema: luna_pinyin_simp"));

        let reloaded = patcher::load_unified_config(u_str);
        assert!(reloaded.rime_ice_toggles.spelling_hints);
        assert!(reloaded.rime_ice_toggles.full_shape);
        assert!(reloaded.rime_ice_toggles.ascii_punct);
        assert!(!reloaded.rime_ice_toggles.traditionalization);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_primary_schema_user_yaml_sync() {
        use crate::patcher::SchemaItem;
        let temp_dir = std::env::temp_dir().join(format!("rimetune_schema_sync_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(temp_dir.join("rime_ice.schema.yaml"), "schema:\n  schema_id: rime_ice\n  name: 雾凇拼音\n").unwrap();
        std::fs::write(temp_dir.join("luna_pinyin_simp.schema.yaml"), "schema:\n  schema_id: luna_pinyin_simp\n  name: 朙月拼音·简化字\n").unwrap();

        let mut config = patcher::load_unified_config(u_str);
        config.schemas = vec![
            SchemaItem {
                id: "rime_ice".to_string(),
                name: "雾凇拼音".to_string(),
                enabled: true,
                description: "".to_string(),
                file_path: temp_dir.join("rime_ice.schema.yaml").to_str().unwrap().to_string(),
            },
            SchemaItem {
                id: "luna_pinyin_simp".to_string(),
                name: "朙月拼音·简化字".to_string(),
                enabled: true,
                description: "".to_string(),
                file_path: temp_dir.join("luna_pinyin_simp.schema.yaml").to_str().unwrap().to_string(),
            },
        ];

        let res = patcher::save_unified_config(u_str, config.clone());
        assert!(res.is_ok());

        // 验证 user.yaml 正确写入了 rime_ice
        let user_yaml = std::fs::read_to_string(temp_dir.join("user.yaml")).unwrap();
        assert!(user_yaml.contains("previously_selected_schema: rime_ice"), "user.yaml must record rime_ice as previously_selected_schema");
        assert!(user_yaml.contains("schema_access_time"), "user.yaml must have schema_access_time");

        let scanned = patcher::scan_actual_installed_schemas(u_str);
        assert_eq!(scanned[0].id, "rime_ice");

        // 切换顺序：将 luna_pinyin_simp 设为第 1 方案
        config.schemas = vec![
            SchemaItem {
                id: "luna_pinyin_simp".to_string(),
                name: "朙月拼音·简化字".to_string(),
                enabled: true,
                description: "".to_string(),
                file_path: temp_dir.join("luna_pinyin_simp.schema.yaml").to_str().unwrap().to_string(),
            },
            SchemaItem {
                id: "rime_ice".to_string(),
                name: "雾凇拼音".to_string(),
                enabled: true,
                description: "".to_string(),
                file_path: temp_dir.join("rime_ice.schema.yaml").to_str().unwrap().to_string(),
            },
        ];
        let res2 = patcher::save_unified_config(u_str, config);
        assert!(res2.is_ok());

        let user_yaml2 = std::fs::read_to_string(temp_dir.join("user.yaml")).unwrap();
        assert!(user_yaml2.contains("previously_selected_schema: luna_pinyin_simp"), "user.yaml must switch previously_selected_schema to luna_pinyin_simp");

        let scanned2 = patcher::scan_actual_installed_schemas(u_str);
        assert_eq!(scanned2[0].id, "luna_pinyin_simp");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_double_pinyin_ice_family_and_switcher_hotkeys() {
        let temp_dir = std::env::temp_dir().join(format!("rimetune_test_dp_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        // 模拟用户目录下安装了 rime_ice 和 double_pinyin_mspy
        std::fs::write(temp_dir.join("rime_ice.schema.yaml"), "schema:\n  schema_id: rime_ice\n  name: 雾凇拼音\nswitches:\n  - name: ascii_mode\n  - name: ascii_punct\n  - name: traditionalization\n  - name: emoji\n  - name: full_shape\n  - name: search_single_char\n  - name: dict_comment\n").unwrap();
        std::fs::write(temp_dir.join("double_pinyin_mspy.schema.yaml"), "schema:\n  schema_id: double_pinyin_mspy\n  name: 微软双拼\nswitches:\n  - name: ascii_mode\n  - name: ascii_punct\n  - name: traditionalization\n  - name: emoji\n  - name: full_shape\n  - name: search_single_char\n  - name: dict_comment\n").unwrap();

        let mut config = patcher::load_unified_config(u_str);
        config.schemas = vec![
            patcher::SchemaItem {
                id: "double_pinyin_mspy".to_string(),
                name: "微软双拼".to_string(),
                enabled: true,
                description: "".to_string(),
                file_path: temp_dir.join("double_pinyin_mspy.schema.yaml").to_str().unwrap().to_string(),
            },
            patcher::SchemaItem {
                id: "rime_ice".to_string(),
                name: "雾凇拼音".to_string(),
                enabled: true,
                description: "".to_string(),
                file_path: temp_dir.join("rime_ice.schema.yaml").to_str().unwrap().to_string(),
            },
        ];

        // 开启万象语言模型与词典释义，配置 switcher_hotkeys 包含 Control+Shift+grave
        config.rime_ice_toggles.enable_grammar = true;
        config.rime_ice_toggles.grammar_model = "wanxiang-lts-zh-hans".to_string();
        config.rime_ice_toggles.dict_comment_chinese_to_english = true;
        config.key_bindings.switcher_hotkeys = vec!["Control+Shift+grave".to_string(), "F4".to_string()];
        config.key_bindings.shift_l = "commit_text".to_string();
        config.key_bindings.shift_r = "inline_ascii".to_string();

        let res = patcher::save_unified_config(u_str, config.clone());
        assert!(res.is_ok(), "save_unified_config failed: {:?}", res);

        // 1. 验证 double_pinyin_mspy.custom.yaml 成功生成且完整包含万象语言模型与词典释义
        let dp_custom = std::fs::read_to_string(temp_dir.join("double_pinyin_mspy.custom.yaml")).expect("double_pinyin_mspy.custom.yaml should exist");
        assert!(dp_custom.contains("grammar/language"), "double_pinyin_mspy must contain grammar/language");
        assert!(dp_custom.contains("wanxiang-lts-zh-hans"), "double_pinyin_mspy must configure wanxiang model");
        assert!(dp_custom.contains("dict_comment_filter"), "double_pinyin_mspy must contain dict_comment_filter");

        // 2. 验证 default.custom.yaml 中 Control+Shift+grave 自动补全了 Linux/X11 的 asciitilde 键位别名
        let default_custom = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        assert!(default_custom.contains("Control+asciitilde"), "default.custom.yaml must contain Control+asciitilde for Linux keysym compatibility");
        assert!(default_custom.contains("Control+Shift+asciitilde"), "default.custom.yaml must contain Control+Shift+asciitilde");
        assert!(default_custom.contains("Shift_L: commit_text"), "default.custom.yaml must contain Shift_L");
        assert!(default_custom.contains("Shift_R: inline_ascii"), "default.custom.yaml must contain Shift_R");

        // 3. 验证再次 load_unified_config 时能无缝反读，且内部 asciitilde 别名不污染 UI 状态
        let reloaded = patcher::load_unified_config(u_str);
        assert!(reloaded.rime_ice_toggles.enable_grammar);
        assert_eq!(reloaded.rime_ice_toggles.grammar_model, "wanxiang-lts-zh-hans");
        assert!(reloaded.key_bindings.switcher_hotkeys.contains(&"Control+Shift+grave".to_string()));
        assert!(!reloaded.key_bindings.switcher_hotkeys.contains(&"Control+asciitilde".to_string()));
        assert_eq!(reloaded.key_bindings.shift_l, "commit_text");
        assert_eq!(reloaded.key_bindings.shift_r, "inline_ascii");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_dict_mount_toggle_and_custom_dict_persistence() {
        let temp_dir = std::env::temp_dir().join(format!("rimetune_dict_sync_test_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        // 准备初始 rime_ice.dict.yaml
        let initial_dict = r#"# Rime dictionary
---
name: rime_ice
version: "0.1"
import_tables:
  - cn_dicts/8105
  # - cn_dicts/41448
  - cn_dicts/base
  - cn_dicts/ext
  - cn_dicts/tencent
  - cn_dicts/others
...
"#;
        std::fs::write(temp_dir.join("rime_ice.dict.yaml"), initial_dict).unwrap();

        // 1. 验证初始状态探测
        let mut cfg = patcher::load_unified_config(u_str);
        assert!(!cfg.rime_ice_toggles.dict_large_char, "41448 should initially be disabled");
        assert!(cfg.rime_ice_toggles.dict_base, "base should initially be enabled");
        assert!(cfg.rime_ice_toggles.dict_ext, "ext should initially be enabled");
        assert!(cfg.rime_ice_toggles.dict_tencent, "tencent should initially be enabled");
        assert!(cfg.rime_ice_toggles.dict_others, "others should initially be enabled");

        // 2. 关闭 cn_dicts/ext
        let mounts = patcher::toggle_dict_mount_table(u_str, "rime_ice", "cn_dicts/ext", false).unwrap();
        let ext_item = mounts.mounted_tables.iter().find(|t| t.name == "cn_dicts/ext").unwrap();
        assert!(!ext_item.enabled, "ext must be reported as disabled in mounts_info");

        // 验证探测结果即刻反映 ext 为 false
        let cfg_after_toggle = patcher::load_unified_config(u_str);
        assert!(!cfg_after_toggle.rime_ice_toggles.dict_ext, "dict_ext must be detected as false from rime_ice.dict.yaml");

        // 3. 模拟导入自定义词库并保存部署
        cfg.schemas = vec![patcher::SchemaItem {
            id: "rime_ice".to_string(),
            name: "雾凇拼音".to_string(),
            description: "雾凇拼音".to_string(),
            file_path: temp_dir.join("rime_ice.schema.yaml").to_string_lossy().to_string(),
            enabled: true,
        }];
        cfg.rime_ice_toggles.dict_ext = false;
        let custom_dir = temp_dir.join("custom_dicts");
        std::fs::create_dir_all(&custom_dir).unwrap();
        std::fs::write(custom_dir.join("test_dict.dict.yaml"), "# custom dict").unwrap();

        cfg.custom_dicts.push(patcher::CustomDictItem {
            name: "custom_dicts/test_dict".to_string(),
            file_name: "test_dict.dict.yaml".to_string(),
            full_path: custom_dir.join("test_dict.dict.yaml").to_string_lossy().to_string(),
            description: "测试自定义词库".to_string(),
            enabled: true,
            size_kb: 1.0,
        });

        patcher::save_unified_config(u_str, cfg.clone()).unwrap();

        // 4. 验证 rime_ice.extended.dict.yaml 的生成内容
        let ext_dict_content = std::fs::read_to_string(temp_dir.join("rime_ice.extended.dict.yaml")).unwrap();
        assert!(ext_dict_content.contains("cn_dicts/8105"), "extended dict must contain 8105");
        assert!(ext_dict_content.contains("cn_dicts/base"), "extended dict must contain base");
        assert!(ext_dict_content.contains("# - cn_dicts/ext"), "extended dict must contain commented out ext");
        assert!(!ext_dict_content.contains("\n  - cn_dicts/ext"), "extended dict must NOT contain enabled ext");
        assert!(ext_dict_content.contains("custom_dicts/test_dict"), "extended dict must contain custom dict");

        // 5. 验证保存后全量重读时：ext 保持关闭，custom dict 保持开启
        let reloaded_cfg = patcher::load_unified_config(u_str);
        assert!(!reloaded_cfg.rime_ice_toggles.dict_ext, "ext must remain disabled after saving and reloading");
        assert!(reloaded_cfg.rime_ice_toggles.dict_base, "base must remain enabled");
        let reloaded_custom = reloaded_cfg.custom_dicts.iter().find(|d| d.name == "custom_dicts/test_dict").unwrap();
        assert!(reloaded_custom.enabled, "custom dict must remain enabled");

        // 6. 在 extended 存在的情况下，通过 toggle_dict_mount_table 重新启用 ext
        let mounts_re_enabled = patcher::toggle_dict_mount_table(u_str, "rime_ice", "cn_dicts/ext", true).unwrap();
        let re_ext = mounts_re_enabled.mounted_tables.iter().find(|t| t.name == "cn_dicts/ext").unwrap();
        assert!(re_ext.enabled, "ext must be re-enabled");

        let ext_dict_synced = std::fs::read_to_string(temp_dir.join("rime_ice.extended.dict.yaml")).unwrap();
        assert!(ext_dict_synced.contains("cn_dicts/ext"), "extended dict must have ext restored");

        let rime_ice_synced = std::fs::read_to_string(temp_dir.join("rime_ice.dict.yaml")).unwrap();
        assert!(rime_ice_synced.contains("- cn_dicts/ext"), "rime_ice.dict.yaml must have - cn_dicts/ext restored");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_toggle_table_inline_comments_and_deduplication() {
        let temp_dir = std::env::temp_dir().join(format!("rimetune_comment_test_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let dict_file = temp_dir.join("test.dict.yaml");

        // 包含行内注释、历史损坏缺少 # 的注释、以及重复行
        let content = r#"# Rime dictionary
---
name: test
import_tables:
  - cn_dicts/8105       # 通用汉字
  - cn_dicts/base       # 基础词库
  - cn_dicts/base       # 基础词库重复行
  - cn_dicts/41448      大字表生僻字无井号
...
"#;
        std::fs::write(&dict_file, content).unwrap();

        // 1. 关闭 cn_dicts/base：行内注释必须保留 #，且重复行被清除
        let res = patcher::toggle_table_in_file(&dict_file, "cn_dicts/base", false);
        assert!(res.is_ok());
        let read1 = std::fs::read_to_string(&dict_file).unwrap();
        assert!(read1.contains("# - cn_dicts/base"), "must comment out base");
        assert!(read1.contains("# 基础词库"), "comment must retain its hash symbol");
        assert_eq!(read1.matches("cn_dicts/base").count(), 1, "duplicates must be eliminated");

        // 2. 重新开启 cn_dicts/base：行内注释必须保留 #
        let res2 = patcher::toggle_table_in_file(&dict_file, "cn_dicts/base", true);
        assert!(res2.is_ok());
        let read2 = std::fs::read_to_string(&dict_file).unwrap();
        assert!(read2.contains("- cn_dicts/base"), "must uncomment base");
        assert!(read2.contains("# 基础词库"), "comment must retain its hash symbol");
        assert_eq!(read2.matches("cn_dicts/base").count(), 1, "must remain deduplicated");

        // 3. 关闭 cn_dicts/41448：之前缺少 # 的注释应当被自愈
        let res3 = patcher::toggle_table_in_file(&dict_file, "cn_dicts/41448", false);
        assert!(res3.is_ok());
        let read3 = std::fs::read_to_string(&dict_file).unwrap();
        assert!(read3.contains("# - cn_dicts/41448"), "must comment out 41448");
        assert!(read3.contains("# 大字表生僻字无井号"), "healed comment must have hash symbol");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_detect_system_applications_and_app_options_save() {
        // 1. 验证检测系统应用功能
        let apps = detector::detect_system_applications();
        assert!(!apps.is_empty(), "system applications should not be empty");

        // 2. 验证 app_options 包含 false 也能完整保存和重载
        let temp_dir = std::env::temp_dir().join(format!("rimetune_app_opts_test_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        let mut cfg = patcher::load_unified_config(u_str);
        cfg.app_options = vec![
            patcher::AppOptionItem {
                app_name: "custom_editor".to_string(),
                ascii_mode: false,
                inline_preedit: false,
            },
            patcher::AppOptionItem {
                app_name: "custom_term".to_string(),
                ascii_mode: true,
                inline_preedit: true,
            },
        ];

        patcher::save_unified_config(u_str, cfg).unwrap();

        let reloaded = patcher::load_unified_config(u_str);
        let editor = reloaded.app_options.iter().find(|a| a.app_name == "custom_editor");
        assert!(editor.is_some(), "custom_editor with both false must not be lost");
        assert!(!editor.unwrap().ascii_mode);
        assert!(!editor.unwrap().inline_preedit);

        let term = reloaded.app_options.iter().find(|a| a.app_name == "custom_term");
        assert!(term.is_some(), "custom_term must exist");
        assert!(term.unwrap().ascii_mode);
        assert!(term.unwrap().inline_preedit);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_schema_store_catalog_zip_extraction_and_manifest() {
        use std::io::Write;

        let temp_dir = std::env::temp_dir().join(format!(
            "rimetune_test_schema_store_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        // 1. 预置用户自定义文件，验证解压绝不覆盖
        std::fs::write(temp_dir.join("default.custom.yaml"), "patch:\n  # user custom\n").unwrap();
        std::fs::write(temp_dir.join("custom_phrase.txt"), "我的短语\twddy\t100\n").unwrap();

        // 2. 构造一个模拟 GitHub 仓库归档的 zip（带顶层包裹目录 + 恶意路径 + 用户文件 + 正常方案文件）
        let zip_path = temp_dir.join("sample_archive.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();

            zw.start_file("rime-ice-main/rime_ice.schema.yaml", opts).unwrap();
            zw.write_all(b"schema:\n  schema_id: rime_ice\nengine:\n  filters:\n    - lua_filter@*dict_comment_filter\n").unwrap();

            zw.start_file("rime-ice-main/lua/dict_comment_filter.lua", opts).unwrap();
            zw.write_all(b"-- dict comment lua\n").unwrap();

            zw.start_file("rime-ice-main/default.custom.yaml", opts).unwrap();
            zw.write_all(b"SHOULD_NOT_OVERWRITE\n").unwrap();

            zw.start_file("rime-ice-main/custom_phrase.txt", opts).unwrap();
            zw.write_all(b"SHOULD_NOT_OVERWRITE_PHRASES\n").unwrap();

            zw.start_file("rime-ice-main/.github/workflows/ci.yml", opts).unwrap();
            zw.write_all(b"name: ci\n").unwrap();

            zw.start_file("../escape.txt", opts).unwrap();
            zw.write_all(b"evil").unwrap();

            zw.finish().unwrap();
        }

        let (extracted_files, skipped) = schema_store::extract_zip_safely(&zip_path, &temp_dir).unwrap();
        assert_eq!(extracted_files.len(), 2, "只应解压 rime_ice.schema.yaml 与 lua/dict_comment_filter.lua");
        assert_eq!(skipped, 2, "应跳过并保护已存在的 default.custom.yaml 与 custom_phrase.txt");
        assert!(extracted_files.contains(&"rime_ice.schema.yaml".to_string()));
        assert!(extracted_files.contains(&"lua/dict_comment_filter.lua".to_string()));

        assert!(temp_dir.join("rime_ice.schema.yaml").exists());
        assert!(temp_dir.join("lua/dict_comment_filter.lua").exists());
        assert!(!temp_dir.join(".github").exists());
        assert!(!temp_dir.join("rime-ice-main").exists(), "应自动剥离 GitHub 归档单层包裹目录");

        assert_eq!(
            std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap(),
            "patch:\n  # user custom\n"
        );
        assert_eq!(
            std::fs::read_to_string(temp_dir.join("custom_phrase.txt")).unwrap(),
            "我的短语\twddy\t100\n"
        );

        // 3. 验证目录探测、清单读写与更新比较逻辑
        std::fs::write(temp_dir.join("wanxiang-lts-zh-hans.gram"), b"gram").unwrap();

        // 测试 gzip 解压（模拟 Qwen3-14B 模型与校准词库）
        let gz_src = temp_dir.join("qwen14b-zh-hans.gram.gz");
        {
            use flate2::write::GzEncoder;
            use flate2::Compression;
            let f = std::fs::File::create(&gz_src).unwrap();
            let mut enc = GzEncoder::new(f, Compression::default());
            enc.write_all(b"QWEN14B_GRAM_PAYLOAD").unwrap();
            enc.finish().unwrap();
        }
        schema_store::decompress_gzip_file(&gz_src, &temp_dir.join("qwen14b-zh-hans.gram")).unwrap();
        assert_eq!(
            std::fs::read(temp_dir.join("qwen14b-zh-hans.gram")).unwrap(),
            b"QWEN14B_GRAM_PAYLOAD"
        );
        std::fs::create_dir_all(temp_dir.join("custom_dicts")).unwrap();
        std::fs::write(temp_dir.join("custom_dicts/cs_ai.dict.yaml"), "name: cs_ai\n").unwrap();
        std::fs::write(temp_dir.join("custom_dicts/idiom.dict.yaml"), "name: idiom\n").unwrap();

        let catalog = schema_store::get_catalog_with_local_state(u_str);
        assert_eq!(catalog.len(), 10, "应包含 5 个开源方案 + 2 个语法模型 + 2 个扩展词库包 + 1 个可选 Lua 插件");
        assert!(catalog.iter().any(|i| i.id == "shi_emoji" && i.kind == "plugin"));

        let wx = catalog.iter().find(|i| i.id == "wanxiang").unwrap();
        assert_eq!(wx.variants.len(), 12, "万象应包含 Base/Lite/Pure + 9 种 Pro 辅助码变体");

        let qwen_gram = catalog.iter().find(|i| i.id == "qwen14b_grammar").unwrap();
        assert!(qwen_gram.detected_locally);
        let qwen_dicts = catalog.iter().find(|i| i.id == "qwen14b_dicts").unwrap();
        assert_eq!(qwen_dicts.variants.len(), 6);
        assert!(qwen_dicts.detected_locally);
        assert_eq!(qwen_dicts.installed_variants, vec!["cs_ai".to_string()]);
        let frost_cells = catalog.iter().find(|i| i.id == "frost_cell_dicts").unwrap();
        assert_eq!(frost_cells.variants.len(), 23);
        assert!(frost_cells.detected_locally);
        assert_eq!(frost_cells.installed_variants, vec!["idiom".to_string()]);

        let harry = catalog.iter().find(|i| i.id == "rime_ice_harry").unwrap();
        assert!(harry.detected_locally);
        let official = catalog.iter().find(|i| i.id == "rime_ice_official").unwrap();
        assert!(!official.detected_locally, "检测到 Harry 版特征时，不应同时把官方原版误判为已安装");
        let gram = catalog.iter().find(|i| i.id == "wanxiang_grammar").unwrap();
        assert!(gram.detected_locally);

        // 切换为官方原版 rime_ice.schema.yaml（不含 dict_comment_filter / markdown）后应互斥识别为官方原版
        std::fs::write(temp_dir.join("rime_ice.schema.yaml"), "schema:\n  schema_id: rime_ice\n").unwrap();
        let catalog_official = schema_store::get_catalog_with_local_state(u_str);
        assert!(!catalog_official.iter().find(|i| i.id == "rime_ice_harry").unwrap().detected_locally);
        assert!(catalog_official.iter().find(|i| i.id == "rime_ice_official").unwrap().detected_locally);

        // 4. 镜像 URL 拼接与更新判断
        assert_eq!(
            schema_store::apply_mirror_url("https://github.com/a/b.zip", Some("https://ghfast.top")),
            "https://ghfast.top/https://github.com/a/b.zip"
        );
        assert_eq!(
            schema_store::apply_mirror_url("https://github.com/a/b.zip", None),
            "https://github.com/a/b.zip"
        );
        assert!(schema_store::compute_has_update(Some("v18.2.0"), Some("2026-11-01"), "v18.2.1", "2026-11-23"));
        assert!(!schema_store::compute_has_update(Some("v18.2.1"), Some("2026-11-23"), "v18.2.1", "2026-11-23"));

        // 5. 测试卸载与用户配置保护（只删清单追踪文件、清理空目录、绝不删 custom.yaml 与 custom_phrase.txt）
        let mut manifest = schema_store::InstalledSchemaManifest::default();
        manifest.records.insert(
            "rime_ice_harry".to_string(),
            schema_store::InstalledSchemaRecord {
                id: "rime_ice_harry".to_string(),
                variant: "main".to_string(),
                version: "abc1234".to_string(),
                updated_at: "2026-12-06".to_string(),
                installed_at: "2026-12-06".to_string(),
                source_url: "https://example.com/a.zip".to_string(),
                files: vec![
                    "rime_ice.schema.yaml".to_string(),
                    "lua/dict_comment_filter.lua".to_string(),
                    "default.custom.yaml".to_string(), // 即使清单误包含，也必须被保护
                ],
                variant_versions: std::collections::HashMap::new(),
            },
        );
        let removed = schema_store::uninstall_item_files_internal(u_str, "rime_ice_harry", &mut manifest);
        assert_eq!(removed, 2, "应只删除 2 个方案文件，保护 default.custom.yaml");
        assert!(!temp_dir.join("rime_ice.schema.yaml").exists());
        assert!(!temp_dir.join("lua/dict_comment_filter.lua").exists());
        assert!(!temp_dir.join("lua").exists(), "空子目录 lua/ 应被自动清理");
        assert!(temp_dir.join("default.custom.yaml").exists(), "用户 custom.yaml 绝不可被卸载删除");
        assert!(temp_dir.join("custom_phrase.txt").exists(), "用户 custom_phrase.txt 绝不可被卸载删除");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_candidate_sorting_and_pin_cand_roundtrip() {
        let temp_dir = std::env::temp_dir().join(format!(
            "rimetune_test_sorting_pin_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(
            temp_dir.join("default.custom.yaml"),
            "patch:\n  schema_list:\n    - schema: rime_ice\n    - schema: double_pinyin_flypy\n",
        )
        .unwrap();

        let ice_schema = r#"schema:
  schema_id: rime_ice
  name: 雾凇拼音
pin_cand_filter:
  - "d\t的"
  - "m\t吗 嘛"
  - "hm\t后面"
long_word_filter:
  count: 2
  idx: 4
reduce_english_filter:
  mode: custom
  idx: 2
"#;
        let flypy_schema = r#"schema:
  schema_id: double_pinyin_flypy
  name: 小鹤双拼
pin_cand_filter:
  - "d\t的"
reduce_english_filter:
  mode: custom
  idx: 2
"#;
        std::fs::write(temp_dir.join("rime_ice.schema.yaml"), ice_schema).unwrap();
        std::fs::write(temp_dir.join("double_pinyin_flypy.schema.yaml"), flypy_schema).unwrap();

        // 1. 测试从 schema.yaml 读取默认置顶与排序参数
        let ice_state = patcher::get_schema_toggles_and_fuzzy(u_str, "rime_ice");
        assert!(ice_state.toggles.enable_user_dict);
        assert!(ice_state.toggles.enable_long_word_filter);
        assert_eq!(ice_state.toggles.reduce_english_mode, "custom");
        assert_eq!(
            ice_state.toggles.pin_cand_rules,
            vec![
                patcher::PinCandRule { code: "d".to_string(), candidates: "的".to_string() },
                patcher::PinCandRule { code: "m".to_string(), candidates: "吗 嘛".to_string() },
                patcher::PinCandRule { code: "hm".to_string(), candidates: "后面".to_string() },
            ]
        );

        // 2. 修改并保存：关闭自动调频、关闭长词优先、英文降权改为 all、自定义置顶规则
        let mut config = patcher::load_unified_config(u_str);
        config.rime_ice_toggles.enable_user_dict = false;
        config.rime_ice_toggles.enable_long_word_filter = false;
        config.rime_ice_toggles.reduce_english_mode = "all".to_string();
        config.rime_ice_toggles.pin_cand_rules = vec![
            patcher::PinCandRule { code: "hm".to_string(), candidates: "号码 后面".to_string() },
            patcher::PinCandRule { code: "ni hao".to_string(), candidates: "你好 > 拟好".to_string() },
        ];
        patcher::save_unified_config(u_str, config).unwrap();

        let ice_custom = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        assert!(ice_custom.contains(r#""translator/enable_user_dict": false"#));
        assert!(ice_custom.contains(r#""long_word_filter/idx": 9999"#));
        assert!(ice_custom.contains(r#""reduce_english_filter/mode": all"#));
        assert!(ice_custom.contains(r#""hm\t号码 后面""#));
        assert!(ice_custom.contains(r#""ni hao\t你好 > 拟好""#));

        // 双拼不挂载 long_word_filter
        let flypy_custom = std::fs::read_to_string(temp_dir.join("double_pinyin_flypy.custom.yaml")).unwrap();
        assert!(flypy_custom.contains(r#""translator/enable_user_dict": false"#));
        assert!(!flypy_custom.contains("long_word_filter"));

        // 3. 验证往返重载准确还原
        let reloaded = patcher::load_unified_config(u_str);
        assert!(!reloaded.rime_ice_toggles.enable_user_dict);
        assert!(!reloaded.rime_ice_toggles.enable_long_word_filter);
        assert_eq!(reloaded.rime_ice_toggles.reduce_english_mode, "all");
        assert_eq!(reloaded.rime_ice_toggles.pin_cand_rules.len(), 2);
        assert_eq!(reloaded.rime_ice_toggles.pin_cand_rules[0].code, "hm");
        assert_eq!(reloaded.rime_ice_toggles.pin_cand_rules[0].candidates, "号码 后面");

        // 4. 清空 pin_cand_rules 并设为 none，确保不会回退继承 schema.yaml 默认置顶
        let mut cleared = reloaded;
        cleared.rime_ice_toggles.reduce_english_mode = "none".to_string();
        cleared.rime_ice_toggles.pin_cand_rules = vec![];
        patcher::save_unified_config(u_str, cleared).unwrap();

        let ice_cleared_yaml = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        assert!(ice_cleared_yaml.contains(r#""pin_cand_filter": []"#));
        assert!(ice_cleared_yaml.contains(r#""reduce_english_filter/mode": none"#));

        let reloaded_cleared = patcher::load_unified_config(u_str);
        assert_eq!(reloaded_cleared.rime_ice_toggles.reduce_english_mode, "none");
        assert!(
            reloaded_cleared.rime_ice_toggles.pin_cand_rules.is_empty(),
            "显式清空 pin_cand_filter 后绝不可回退继承 schema.yaml 默认值"
        );
        let reloaded_ice_state = patcher::get_schema_toggles_and_fuzzy(u_str, "rime_ice");
        assert!(reloaded_ice_state.toggles.pin_cand_rules.is_empty());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_macos_squirrel_color_and_layout_roundtrip() {
        let base_dir = std::env::temp_dir().join(format!(
            "rimetune_test_macos_squirrel_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let temp_dir = base_dir.join("Library/Rime");
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        let mut cfg = patcher::load_unified_config(u_str);
        cfg.style.horizontal = false;
        cfg.style.color_scheme = "matcha".to_string();
        cfg.style.font_face = "霞鹜文楷".to_string();
        cfg.style.font_point = 20;
        cfg.style.margin_x = 12;
        cfg.style.margin_y = 3;
        cfg.style.candidate_spacing = 4;
        cfg.style.corner_radius = 8;
        cfg.style.hilited_corner_radius = 4;
        cfg.style.border_width = 1;
        cfg.preset_schemes.push(patcher::ColorSchemeItem {
            id: "matcha".to_string(),
            name: "抹茶/matcha".to_string(),
            author: "AIME".to_string(),
            color_format: Some("argb".to_string()),
            back_color: "#F4F9F1".to_string(),
            text_color: "#4D7C0F".to_string(),
            label_color: "#9CB88A".to_string(),
            candidate_text_color: "#1A2E05".to_string(),
            hilited_text_color: "#365314".to_string(),
            hilited_back_color: "#65A30D".to_string(),
            hilited_candidate_text_color: Some("#F7FEE7".to_string()),
            hilited_candidate_back_color: Some("#4D7C0F".to_string()),
            hilited_comment_text_color: Some("#D9F99D".to_string()),
            hilited_mark_color: None,
            shadow_color: None,
            border_color: "#4D7C0F".to_string(),
            comment_text_color: "#84A36B".to_string(),
        });

        // 第 1 次保存：应输出 macOS 鼠须管原生 ABGR (0x0f7c4d)、英文 CoreText 字体名以及 border_width/border_height/line_spacing
        patcher::save_unified_config(u_str, cfg).unwrap();
        let sq_yaml = std::fs::read_to_string(temp_dir.join("squirrel.custom.yaml")).unwrap();
        assert!(sq_yaml.contains(r#""style/candidate_list_layout": stacked"#));
        assert!(sq_yaml.contains(r#""style/font_face": "LXGW WenKai""#));
        assert!(sq_yaml.contains(r#""style/border_width": 12"#));
        assert!(sq_yaml.contains(r#""style/border_height": 3"#));
        assert!(sq_yaml.contains(r#""style/line_spacing": 4"#));
        assert!(sq_yaml.contains(r#""preset_color_schemes/matcha/hilited_candidate_back_color": 0x0f7c4d"#));

        // 重载并第 2 次保存：绝不可发生红蓝反转 (#4D7C0F 必须保持 #4D7C0F，文件必须保持 0x0f7c4d)
        let reloaded1 = patcher::load_unified_config(u_str);
        assert_eq!(reloaded1.style.margin_x, 12);
        assert_eq!(reloaded1.style.margin_y, 3);
        assert_eq!(reloaded1.style.candidate_spacing, 4);
        assert_eq!(reloaded1.style.border_width, 0);
        let matcha1 = reloaded1.preset_schemes.iter().find(|s| s.id == "matcha").unwrap();
        assert_eq!(matcha1.hilited_candidate_back_color.as_deref(), Some("#4D7C0F"));

        patcher::save_unified_config(u_str, reloaded1).unwrap();
        let sq_yaml2 = std::fs::read_to_string(temp_dir.join("squirrel.custom.yaml")).unwrap();
        assert!(
            sq_yaml2.contains(r#""preset_color_schemes/matcha/hilited_candidate_back_color": 0x0f7c4d"#),
            "二次保存后颜色绝不可红蓝反转，实际内容:\n{}",
            sq_yaml2
        );

        let _ = std::fs::remove_dir_all(&base_dir);
    }

    #[test]
    fn test_wanxiang_custom_dict_tone_conversion_and_packs() {
        let temp_dir = std::env::temp_dir().join("rimetune_test_wx_tone_conv");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(temp_dir.join("dicts")).unwrap();
        std::fs::create_dir_all(temp_dir.join("custom_dicts")).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        let zi_dict = "\
---
name: zi
version: \"1.0\"
sort: by_weight
...
不\tbù;iy\t90000
约\tyuē;ss\t50000
而\tér;er\t80000
同\ttóng;tk\t70000
银\tyín;jn\t60000
行\txíng;cr\t85000
行\tháng;cr\t45000
走\tzǒu;tu\t60000
绿\tlǜ;ss\t40000
色\tsè;db\t50000
略\tlüè;tn\t35000
过\tguò;cz\t75000
模\tmó;mu\t42000
型\txíng;kj\t41000
";
        std::fs::write(temp_dir.join("dicts/zi.dict.yaml"), zi_dict).unwrap();
        std::fs::write(
            temp_dir.join("wanxiang.schema.yaml"),
            "schema:\n  schema_id: wanxiang\n  name: 万象拼音\n",
        )
        .unwrap();

        std::fs::write(
            temp_dir.join("custom_phrase.dict.yaml"),
            "---\nname: custom_phrase\n...\n吧\tb\t5\n",
        )
        .unwrap();

        let raw_custom = "\
---
name: idiom
version: \"1.0\"
sort: by_weight
...
不约而同\tbu yue er tong\t978
银行\tyin hang\t500
行走\txing zou\t500
绿色\tlv se\t300
略过\tlue guo\t200
DeepSeek\tdeepseek\t98
GPT模型\tgpt mo xing\t100
阿爸\tā bà\t716
不约
";
        let src_dict = temp_dir.join("custom_dicts/idiom.dict.yaml");
        std::fs::write(&src_dict, raw_custom).unwrap();

        assert_eq!(patcher::strip_pinyin_tones("lüè"), "lve");
        assert_eq!(patcher::strip_pinyin_tones("bù"), "bu");
        assert!(patcher::has_pinyin_tone_mark("bù yuē"));
        assert!(!patcher::has_pinyin_tone_mark("bu yue"));

        let mut cfg = patcher::load_unified_config(u_str);
        assert_eq!(cfg.custom_dicts.len(), 1, "custom_phrase.dict.yaml 不应被误扫为外挂词库");
        assert!(!cfg.custom_dicts[0].enabled);
        cfg.custom_dicts[0].enabled = true;
        patcher::save_unified_config(u_str, cfg).unwrap();

        let wx_dict_path = temp_dir.join("wx_pack_idiom.dict.yaml");
        assert!(wx_dict_path.exists(), "应在根目录生成扁平词典 wx_pack_idiom.dict.yaml");
        let converted = std::fs::read_to_string(&wx_dict_path).unwrap();
        assert!(converted.contains("name: wx_pack_idiom"));
        assert!(converted.contains("不约而同\tbù yuē ér tóng\t978"));
        assert!(converted.contains("银行\tyín háng\t500"));
        assert!(converted.contains("行走\txíng zǒu\t500"));
        assert!(converted.contains("绿色\tlǜ sè\t300"));
        assert!(converted.contains("略过\tlüè guò\t200"));
        assert!(!converted.contains("DeepSeek\tdeepseek"));
        assert!(!converted.contains("GPT模型\tgpt"));
        assert!(converted.contains("阿爸\tā bà\t716"));
        assert!(converted.contains("不约\tbù yuē"));
        assert_eq!(std::fs::read_to_string(&src_dict).unwrap(), raw_custom);

        let wx_custom = std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap();
        assert!(wx_custom.contains("\"translator/packs\":"));
        assert!(wx_custom.contains("- wx_pack_idiom"));
        assert!(wx_custom.contains("\"translator/spelling_hints\": 30"));
        assert!(wx_custom.contains("\"translator/always_show_comments\": true"));

        let rescanned = patcher::scan_custom_dicts(u_str);
        assert_eq!(rescanned.len(), 1);
        assert!(rescanned[0].enabled);

        let mut cfg2 = patcher::load_unified_config(u_str);
        cfg2.custom_dicts[0].enabled = false;
        patcher::save_unified_config(u_str, cfg2).unwrap();
        let wx_custom2 = std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap();
        assert!(wx_custom2.contains("\"translator/packs\": []"));
        let rescanned2 = patcher::scan_custom_dicts(u_str);
        assert!(!rescanned2[0].enabled);

        patcher::delete_custom_dict_file(u_str, "idiom.dict.yaml").unwrap();
        assert!(!src_dict.exists());
        assert!(!wx_dict_path.exists());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_save_weasel_config_leaves_schema_patches_untouched() {
        let temp_dir = std::env::temp_dir().join(format!(
            "rimetune_test_weasel_only_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        let original_wx = "# user wanxiang patch\npatch:\n  \"translator/spelling_hints\": 30\n  \"switches/@9/reset\": 0\n";
        let original_def = "# user default patch\npatch:\n  schema_list:\n    - schema: wanxiang\n";
        std::fs::write(temp_dir.join("wanxiang.schema.yaml"), "schema:\n  schema_id: wanxiang\n").unwrap();
        std::fs::write(temp_dir.join("wanxiang.custom.yaml"), original_wx).unwrap();
        std::fs::write(temp_dir.join("default.custom.yaml"), original_def).unwrap();

        let mut cfg = patcher::load_unified_config(u_str);
        assert!(!cfg.rime_ice_toggles.spelling_hints, "万象 translator/spelling_hints: 30 且 tone_hint reset=0 时不应误判为开启注音");
        cfg.style.color_scheme = "nord".to_string();
        cfg.style.color_scheme_dark = Some("aqua".to_string());
        // 即使内存中 spelling_hints 被误设为 true，仅保存外观也绝不能改动 wanxiang.custom.yaml / default.custom.yaml
        cfg.rime_ice_toggles.spelling_hints = true;
        patcher::save_weasel_config(u_str, &cfg).unwrap();

        let host_file = if cfg!(target_os = "macos") {
            "squirrel.custom.yaml"
        } else if cfg!(target_os = "linux") {
            "fcitx5.custom.yaml"
        } else {
            "weasel.custom.yaml"
        };
        assert!(temp_dir.join(host_file).exists(), "应写入当前平台前端配置文件: {}", host_file);
        if !cfg!(target_os = "linux") {
            let after = std::fs::read_to_string(temp_dir.join(host_file)).unwrap();
            assert!(after.contains("\"style/color_scheme\": \"nord\""));
            assert!(after.contains("\"style/color_scheme_dark\": \"aqua\""));
        }
        assert_eq!(
            std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap(),
            original_wx,
            "仅保存皮肤时绝不应修改 wanxiang.custom.yaml（未显式覆写 menu/page_size）"
        );
        let default_after = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        assert!(
            default_after.contains("\"menu/page_size\": 5"),
            "仅保存皮肤时应同步写入 default.custom.yaml 的 menu/page_size，使候选词个数滑块生效"
        );
        assert!(
            default_after.contains("schema_list:\n    - schema: wanxiang\n"),
            "同步 menu/page_size 时必须无损保留 default.custom.yaml 的 schema_list"
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_wanxiang_preserves_speller_algebra_for_slash_switch() {
        let temp_dir = std::env::temp_dir().join(format!(
            "rimetune_test_wx_algebra_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(
            temp_dir.join("wanxiang_pro.schema.yaml"),
            "schema:\n  schema_id: wanxiang_pro\n  name: 万象拼音Pro\n",
        )
        .unwrap();
        std::fs::write(
            temp_dir.join("wanxiang_pro.custom.yaml"),
            r#"patch:
  "speller/algebra":
    - wanxiang_algebra:/pro/自然码
    - wanxiang_algebra:/pro/直接辅助
"#,
        )
        .unwrap();

        let cfg = patcher::load_unified_config(u_str);
        patcher::save_unified_config(u_str, cfg).unwrap();

        let saved = std::fs::read_to_string(temp_dir.join("wanxiang_pro.custom.yaml")).unwrap();
        patcher::validate_yaml(&saved, "wanxiang_pro.custom.yaml").unwrap();
        assert!(saved.contains("wanxiang_algebra:/pro/自然码"), "应保留万象双拼规则供 /zrm 切换");
        assert!(saved.contains("wanxiang_algebra:/pro/直接辅助"), "应保留万象辅助码规则供 /jjf /zjf 切换");
        assert!(!saved.contains("\"speller/algebra/+\":"), "双拼布局下不应注入全拼模糊音");

        // 模拟全新安装 wanxiang 基础版（真实 wanxiang.schema.yaml 使用 algebra.__patch 映射格式）
        std::fs::write(
            temp_dir.join("wanxiang.schema.yaml"),
            "schema:\n  schema_id: wanxiang\n  name: 万象拼音\nspeller:\n  algebra:\n    __patch:\n      - wanxiang_algebra:/base/全拼\n",
        )
        .unwrap();
        let cfg2 = patcher::load_unified_config(u_str);
        patcher::save_unified_config(u_str, cfg2).unwrap();
        let saved_base = std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap();
        patcher::validate_yaml(&saved_base, "wanxiang.custom.yaml").unwrap();
        assert!(
            saved_base.contains("  speller/algebra:\n    __patch:\n      - wanxiang_algebra:/base/全拼"),
            "全新基础版应以官方 speller/algebra.__patch 映射格式写入 wanxiang_algebra 规则: {}",
            saved_base
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_no_duplicate_key_binder_bindings_with_build_schema() {
        let temp_dir = std::env::temp_dir().join(format!(
            "rimetune_test_dup_bindings_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(temp_dir.join("build")).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(
            temp_dir.join("rime_ice.schema.yaml"),
            "schema:\n  schema_id: rime_ice\n  name: 雾凇拼音\nswitches:\n  - name: ascii_mode\n    states: [中, 英]\n  - name: emoji\n    states: [💀, 😄]\n",
        )
        .unwrap();
        std::fs::write(
            temp_dir.join("build").join("rime_ice.schema.yaml"),
            r#"schema:
  schema_id: rime_ice
key_binder:
  bindings:
    - { when: has_menu, accept: comma, send: Page_Up }
    - { when: has_menu, accept: period, send: Page_Down }
    - { when: composing, accept: Tab, send: Shift+Right }
"#,
        )
        .unwrap();

        let mut cfg = patcher::load_unified_config(u_str);
        cfg.rime_ice_toggles.emoji = false;
        patcher::save_unified_config(u_str, cfg).unwrap();

        let saved = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        patcher::validate_yaml(&saved, "rime_ice.custom.yaml").unwrap();
        let count = saved.matches("\"key_binder/bindings\"").count();
        assert_eq!(count, 1, "rime_ice.custom.yaml 中只能出现一次 key_binder/bindings，实际 {} 次:\n{}", count, saved);
        assert!(saved.contains("accept: \"Control+e\", toggle: dict_comment"), "应保留 Control+e 快捷键绑定");
        assert!(saved.contains("accept: \"Tab\", send: \"Shift+Right\""), "应保留 build 展开的 Tab 绑定");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_wanxiang_engine_toggles_roundtrip() {
        let temp_dir = std::env::temp_dir().join("rimetune_test_wx_engine_toggles");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(
            temp_dir.join("wanxiang.schema.yaml"),
            "schema:\n  schema_id: wanxiang\n  name: 万象拼音\nspeller:\n  algebra:\n    __patch:\n      - wanxiang_algebra:/base/全拼\n",
        )
        .unwrap();

        let mut cfg = patcher::load_unified_config(u_str);
        cfg.rime_ice_toggles.wx_enable_completion = false;
        cfg.rime_ice_toggles.wx_english_completion = false;
        cfg.rime_ice_toggles.wx_english_spacing = "off".to_string();
        cfg.rime_ice_toggles.wx_slash_symbols = false;
        cfg.rime_ice_toggles.wx_partial_commit = false;
        cfg.rime_ice_toggles.wx_auto_phrase = false;
        cfg.rime_ice_toggles.wx_url_email_recognizer = false;

        patcher::save_unified_config(u_str, cfg).unwrap();

        let saved = std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap();
        patcher::validate_yaml(&saved, "wanxiang.custom.yaml").unwrap();
        assert!(saved.contains("\"translator/enable_completion\": false"));
        assert!(saved.contains("\"wanxiang_english/enable_completion\": false"));
        assert!(saved.contains("\"wanxiang_english/english_spacing\": \"off\""));
        assert!(saved.contains("\"recognizer/patterns/punct\": \"\""));
        assert!(saved.contains("\"partial_commit/control_digits\": false"));
        assert!(saved.contains("\"translator/core_word_length\": 0"));
        assert!(saved.contains("\"recognizer/patterns/url\": \"\""));

        let reloaded = patcher::load_unified_config(u_str);
        assert!(!reloaded.rime_ice_toggles.wx_enable_completion);
        assert!(!reloaded.rime_ice_toggles.wx_english_completion);
        assert_eq!(reloaded.rime_ice_toggles.wx_english_spacing, "off");
        assert!(!reloaded.rime_ice_toggles.wx_slash_symbols);
        assert!(!reloaded.rime_ice_toggles.wx_partial_commit);
        assert!(!reloaded.rime_ice_toggles.wx_auto_phrase);
        assert!(!reloaded.rime_ice_toggles.wx_url_email_recognizer);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
