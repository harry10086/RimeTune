use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BackupSnapshot {
    pub id: String,
    pub timestamp: String,
    pub folder_name: String,
    pub files: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DiffItem {
    pub filename: String,
    pub current_content: String,
    pub backup_content: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MigrationBundleResult {
    pub success: bool,
    pub path: String,
    pub file_count: usize,
    pub message: String,
}

pub fn get_backups_dir(user_dir: &str) -> PathBuf {
    let u_path = PathBuf::from(user_dir);
    let new_dir = u_path.join("rimetune_backups");
    let old_dir = u_path.join("weaseltune_backups");
    // 如果历史旧目录存在且新目录尚未创建，平滑重命名迁移为新目录
    if old_dir.exists() && !new_dir.exists() {
        let _ = fs::rename(&old_dir, &new_dir);
    }
    if new_dir.exists() {
        new_dir
    } else if old_dir.exists() {
        old_dir
    } else {
        new_dir
    }
}

pub fn create_snapshot(user_dir: &str, note: Option<&str>) -> Result<String, String> {
    let u_path = Path::new(user_dir);
    if !u_path.exists() {
        return Err("用户配置目录不存在".to_string());
    }

    let backups_dir = get_backups_dir(user_dir);
    if !backups_dir.exists() {
        fs::create_dir_all(&backups_dir).map_err(|e| e.to_string())?;
    }

    let now_str = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let folder_name = match note {
        Some(n) if !n.trim().is_empty() => format!("{}_{}", now_str, n.trim()),
        _ => now_str.clone(),
    };

    let target_dir = backups_dir.join(&folder_name);
    fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;

    // 拷贝所有 *.custom.yaml、custom_phrase*.txt 以及自定义补丁元数据
    let mut target_files = std::collections::BTreeSet::new();
    let important_files = [
        "default.custom.yaml",
        "weasel.custom.yaml",
        "squirrel.custom.yaml",
        "fcitx5.custom.yaml",
        "rime_ice.custom.yaml",
        "custom_phrase.txt",
        "custom_phrase_double.txt",
        "rimetune_custom_patches.json",
        "weaseltune_custom_patches.json",
    ];
    for f in &important_files {
        target_files.insert(f.to_string());
    }

    if let Ok(entries) = fs::read_dir(u_path) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".custom.yaml") || name.starts_with("custom_phrase") {
                    target_files.insert(name.to_string());
                }
            }
        }
    }

    // 同步纳入 lua/custom/*.lua 自定义脚本
    let lua_custom_dir = u_path.join("lua").join("custom");
    if lua_custom_dir.exists() {
        if let Ok(entries) = fs::read_dir(&lua_custom_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    if let Some(name) = entry.file_name().to_str() {
                        if name.to_ascii_lowercase().ends_with(".lua") {
                            target_files.insert(format!("lua/custom/{}", name));
                        }
                    }
                }
            }
        }
    }

    let mut copied = 0;
    for fname in &target_files {
        let src = u_path.join(fname);
        if src.exists() && src.is_file() {
            let dst = target_dir.join(fname);
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if fs::copy(&src, &dst).is_ok() {
                copied += 1;
            }
        }
    }

    if copied == 0 {
        // 如果没有 custom 文件，尝试把空占位符放入
        let dst_note = target_dir.join("empty.txt");
        let _ = fs::write(dst_note, "初始备份");
    }

    Ok(folder_name)
}

pub fn list_snapshots(user_dir: &str) -> Vec<BackupSnapshot> {
    let backups_dir = get_backups_dir(user_dir);
    let mut list = Vec::new();

    if !backups_dir.exists() {
        return list;
    }

    if let Ok(entries) = fs::read_dir(&backups_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name() {
                    let folder_name = name.to_string_lossy().to_string();
                    let mut files = Vec::new();
                    if let Ok(sub_entries) = fs::read_dir(&path) {
                        for sub in sub_entries.flatten() {
                            let sp = sub.path();
                            if sp.is_file() {
                                if let Some(sub_name) = sub.file_name().to_str() {
                                    files.push(sub_name.to_string());
                                }
                            } else if sp.is_dir() && sub.file_name() == "lua" {
                                let lc = sp.join("custom");
                                if let Ok(lc_entries) = fs::read_dir(&lc) {
                                    for lf in lc_entries.flatten() {
                                        if lf.path().is_file() {
                                            if let Some(lname) = lf.file_name().to_str() {
                                                files.push(format!("lua/custom/{}", lname));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    list.push(BackupSnapshot {
                        id: folder_name.clone(),
                        timestamp: folder_name.chars().take(15).collect(),
                        folder_name,
                        files,
                    });
                }
            }
        }
    }

    // 按时间倒序排序
    list.sort_by(|a, b| b.folder_name.cmp(&a.folder_name));
    list
}

pub fn restore_snapshot(user_dir: &str, snapshot_id: &str) -> Result<String, String> {
    let snapshot_dir = get_backups_dir(user_dir).join(snapshot_id);
    if !snapshot_dir.exists() {
        return Err("指定的备份快照不存在".to_string());
    }

    let u_path = Path::new(user_dir);

    // 在恢复前先自动给当前现场做一次紧急安全快照
    let _ = create_snapshot(user_dir, Some("pre_rollback"));

    // 先校验快照内 *.custom.yaml 合法性（若历史快照含重复键则自动平滑清理后再写入，避免恢复后部署报错）
    let mut restored_files: Vec<(PathBuf, String)> = Vec::new();
    let mut healed_yaml_count = 0usize;
    if let Ok(entries) = fs::read_dir(&snapshot_dir) {
        for entry in entries.flatten() {
            let src = entry.path();
            if src.is_file() {
                if let Some(fname) = src.file_name() {
                    if fname != "empty.txt" {
                        let fname_str = fname.to_string_lossy().to_string();
                        if fname_str.ends_with(".custom.yaml") {
                            let raw = fs::read_to_string(&src)
                                .map_err(|e| format!("读取备份文件 {} 失败: {}", fname_str, e))?;
                            if crate::patcher::validate_yaml(&raw, &fname_str).is_err() {
                                let cleaned = crate::patcher::clean_duplicate_yaml_keys(&raw);
                                crate::patcher::validate_yaml(&cleaned, &fname_str).map_err(|e| {
                                    format!("备份文件 {} YAML 语法已损坏，已阻止恢复以免导致部署失败: {}", fname_str, e)
                                })?;
                                let dst = u_path.join(&fname_str);
                                fs::write(&dst, cleaned)
                                    .map_err(|e| format!("恢复并修复 {} 失败: {}", fname_str, e))?;
                                healed_yaml_count += 1;
                                continue;
                            }
                        }
                        restored_files.push((src, fname_str));
                    }
                }
            }
        }
    }

    for (src, fname_str) in restored_files {
        let dst = u_path.join(&fname_str);
        fs::copy(&src, &dst).map_err(|e| format!("恢复文件 {} 失败: {}", fname_str, e))?;
    }

    // 同步恢复 lua/custom/*.lua
    let snap_lua_custom = snapshot_dir.join("lua").join("custom");
    if snap_lua_custom.exists() {
        let dst_lua_custom = u_path.join("lua").join("custom");
        let _ = fs::create_dir_all(&dst_lua_custom);
        if let Ok(entries) = fs::read_dir(&snap_lua_custom) {
            for entry in entries.flatten() {
                let src = entry.path();
                if src.is_file() {
                    if let Some(fname) = src.file_name() {
                        let dst = dst_lua_custom.join(fname);
                        fs::copy(&src, &dst).map_err(|e| {
                            format!("恢复自定义 Lua 脚本 {} 失败: {}", fname.to_string_lossy(), e)
                        })?;
                    }
                }
            }
        }
    }

    // 自动修复 default.custom.yaml 中可能指向已删除旧方案的 schema_list，避免恢复旧快照后部署报 missing input schema
    let schema_repaired = crate::patcher::repair_default_schema_list(user_dir).unwrap_or(false);

    let mut notes = Vec::new();
    if healed_yaml_count > 0 {
        notes.push(format!("已自动修复 {} 个含重复键的历史 YAML", healed_yaml_count));
    }
    if schema_repaired {
        notes.push("已自动修复失效的 schema_list".to_string());
    }
    if notes.is_empty() {
        Ok(format!("已成功还原至备份: {}", snapshot_id))
    } else {
        Ok(format!("已成功还原至备份: {}（{}）", snapshot_id, notes.join("，")))
    }
}

pub fn compare_diff(user_dir: &str, snapshot_id: &str) -> Vec<DiffItem> {
    let snapshot_dir = get_backups_dir(user_dir).join(snapshot_id);
    let u_path = Path::new(user_dir);
    let mut diffs = Vec::new();

    // 收集所有候选比较文件：snapshot 中的文件 + user_dir 下的 *.custom.yaml / custom_phrase*
    let mut file_set = std::collections::BTreeSet::new();

    let default_check = [
        "default.custom.yaml",
        "weasel.custom.yaml",
        "squirrel.custom.yaml",
        "fcitx5.custom.yaml",
        "rime_ice.custom.yaml",
        "custom_phrase.txt",
        "custom_phrase_double.txt",
        "rimetune_custom_patches.json",
        "weaseltune_custom_patches.json",
    ];
    for f in &default_check {
        file_set.insert(f.to_string());
    }

    if let Ok(entries) = fs::read_dir(&snapshot_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    if name != "empty.txt" {
                        file_set.insert(name.to_string());
                    }
                }
            }
        }
    }

    if let Ok(entries) = fs::read_dir(u_path) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".custom.yaml") || name.starts_with("custom_phrase") {
                    file_set.insert(name.to_string());
                }
            }
        }
    }

    // 对比 lua/custom/*.lua
    for base in &[snapshot_dir.join("lua").join("custom"), u_path.join("lua").join("custom")] {
        if base.exists() {
            if let Ok(entries) = fs::read_dir(base) {
                for entry in entries.flatten() {
                    if entry.path().is_file() {
                        if let Some(name) = entry.file_name().to_str() {
                            if name.to_ascii_lowercase().ends_with(".lua") {
                                file_set.insert(format!("lua/custom/{}", name));
                            }
                        }
                    }
                }
            }
        }
    }

    for fname in file_set {
        let cur_path = u_path.join(&fname);
        let bak_path = snapshot_dir.join(&fname);

        let current_content = if cur_path.exists() && cur_path.is_file() {
            fs::read_to_string(&cur_path).unwrap_or_default()
        } else {
            String::new()
        };

        let backup_content = if bak_path.exists() && bak_path.is_file() {
            fs::read_to_string(&bak_path).unwrap_or_default()
        } else {
            String::new()
        };

        // 规范化换行符避免 CRLF vs LF 产生虚假差异
        let norm_cur = current_content.replace("\r\n", "\n");
        let norm_bak = backup_content.replace("\r\n", "\n");

        if norm_cur != norm_bak {
            diffs.push(DiffItem {
                filename: fname,
                current_content,
                backup_content,
            });
        }
    }

    diffs
}

/// 严格判断相对路径是否属于配置迁移包允许的 1~5 类文件：
/// 1) 根目录 *.custom.yaml
/// 2) 根目录 custom_phrase*.txt
/// 3) custom_dicts/ 下的直属文件（不含旧转换子目录）
/// 4) lua/custom/ 下的直属文件
/// 5) 根目录 rimetune_custom_patches.json / weaseltune_custom_patches.json
pub fn is_allowed_migration_relpath(raw: &str) -> bool {
    let norm = raw.replace('\\', "/");
    if norm.is_empty()
        || norm.starts_with('/')
        || norm.contains(':')
        || norm.split('/').any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return false;
    }

    let parts: Vec<&str> = norm.split('/').collect();
    match parts.as_slice() {
        [fname] => {
            *fname == "rimetune_custom_patches.json"
                || *fname == "weaseltune_custom_patches.json"
                || fname.ends_with(".custom.yaml")
                || (fname.starts_with("custom_phrase") && fname.ends_with(".txt"))
        }
        ["custom_dicts", fname] => !fname.is_empty(),
        ["lua", "custom", fname] => !fname.is_empty(),
        _ => false,
    }
}

/// 将 1~5 类用户核心配置与自定义脚本/词库导出为单个 .zip 迁移包
pub fn export_migration_bundle(user_dir: &str, zip_path: &Path) -> Result<MigrationBundleResult, String> {
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    let u_path = Path::new(user_dir);
    if !u_path.exists() {
        return Err("用户配置目录不存在".to_string());
    }

    let mut rel_files: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    if let Ok(entries) = fs::read_dir(u_path) {
        for entry in entries.flatten() {
            if entry.path().is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    if is_allowed_migration_relpath(name) {
                        rel_files.insert(name.to_string());
                    }
                }
            }
        }
    }

    let custom_dicts = u_path.join("custom_dicts");
    if custom_dicts.exists() {
        if let Ok(entries) = fs::read_dir(&custom_dicts) {
            for entry in entries.flatten() {
                if entry.path().is_file() {
                    if let Some(name) = entry.file_name().to_str() {
                        let rel = format!("custom_dicts/{}", name);
                        if is_allowed_migration_relpath(&rel) {
                            rel_files.insert(rel);
                        }
                    }
                }
            }
        }
    }

    let lua_custom = u_path.join("lua").join("custom");
    if lua_custom.exists() {
        if let Ok(entries) = fs::read_dir(&lua_custom) {
            for entry in entries.flatten() {
                if entry.path().is_file() {
                    if let Some(name) = entry.file_name().to_str() {
                        let rel = format!("lua/custom/{}", name);
                        if is_allowed_migration_relpath(&rel) {
                            rel_files.insert(rel);
                        }
                    }
                }
            }
        }
    }

    if rel_files.is_empty() {
        return Err("当前 Rime 目录中未找到可导出的配置文件".to_string());
    }

    if let Some(parent) = zip_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("创建导出目录失败: {}", e))?;
    }

    let file = fs::File::create(zip_path)
        .map_err(|e| format!("创建迁移包 {} 失败: {}", zip_path.display(), e))?;
    let mut writer = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let mut count = 0usize;
    for rel in &rel_files {
        let src = u_path.join(rel);
        if let Ok(bytes) = fs::read(&src) {
            writer
                .start_file(rel, options)
                .map_err(|e| format!("写入压缩条目 {} 失败: {}", rel, e))?;
            writer
                .write_all(&bytes)
                .map_err(|e| format!("写入压缩数据 {} 失败: {}", rel, e))?;
            count += 1;
        }
    }
    writer
        .finish()
        .map_err(|e| format!("完成压缩包写入失败: {}", e))?;

    Ok(MigrationBundleResult {
        success: true,
        path: zip_path.to_string_lossy().to_string(),
        file_count: count,
        message: format!("已成功导出 {} 个配置文件至 {}", count, zip_path.display()),
    })
}

/// 从 .zip 迁移包安全导入 1~5 类用户核心配置（导入前自动创建 pre_import_bundle 快照并校验路径防穿越）
pub fn import_migration_bundle(user_dir: &str, zip_path: &Path) -> Result<MigrationBundleResult, String> {
    use std::io::Read;

    let u_path = Path::new(user_dir);
    if !u_path.exists() {
        return Err("用户配置目录不存在".to_string());
    }

    let file = fs::File::open(zip_path)
        .map_err(|e| format!("打开迁移包 {} 失败: {}", zip_path.display(), e))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("解析迁移包失败（可能不是有效的 .zip 文件）: {}", e))?;

    let mut valid_indices = Vec::new();
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            if entry.is_file() && is_allowed_migration_relpath(entry.name()) {
                valid_indices.push(i);
            }
        }
    }
    if valid_indices.is_empty() {
        return Err("迁移包中未发现可导入的 RimeTune / WeaselTune 配置文件".to_string());
    }

    let _ = create_snapshot(user_dir, Some("pre_import_bundle"));

    let mut imported_count = 0usize;
    for i in valid_indices {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("读取压缩包条目失败: {}", e))?;
        let rel = entry.name().replace('\\', "/");
        if !is_allowed_migration_relpath(&rel) {
            continue;
        }
        let dst = u_path.join(&rel);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("创建目标目录 {} 失败: {}", parent.display(), e))?;
        }
        let mut buf = Vec::new();
        entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("解压文件 {} 失败: {}", rel, e))?;
        fs::write(&dst, buf)
            .map_err(|e| format!("写入文件 {} 失败: {}", rel, e))?;
        imported_count += 1;
    }

    Ok(MigrationBundleResult {
        success: true,
        path: zip_path.to_string_lossy().to_string(),
        file_count: imported_count,
        message: format!("已成功导入 {} 个配置文件（已自动备份当前配置）！", imported_count),
    })
}

#[cfg(target_os = "windows")]
fn run_ps_dialog(script: &str) -> Result<Option<String>, String> {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("powershell");
    cmd.creation_flags(0x08000000);
    let output = cmd
        .args(["-NoProfile", "-STA", "-Command", script])
        .output()
        .map_err(|e| format!("调出系统文件对话框失败: {}", e))?;
    if !output.status.success() {
        return Err("文件选择对话框异常退出".to_string());
    }
    let hex = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if hex.is_empty() || hex.len() % 2 != 0 {
        return Ok(None);
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        let b = u8::from_str_radix(&hex[i..i + 2], 16)
            .map_err(|_| "解析文件路径编码失败".to_string())?;
        bytes.push(b);
    }
    let path = String::from_utf8(bytes)
        .map_err(|_| "文件路径 UTF-8 解码失败".to_string())?;
    if path.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(path))
    }
}

pub fn pick_export_bundle_path() -> Result<Option<String>, String> {
    let default_name = format!("RimeTune-config-{}.zip", Local::now().format("%Y%m%d"));

    #[cfg(target_os = "windows")]
    {
        let script = format!(
            r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$dialog = New-Object System.Windows.Forms.SaveFileDialog
$dialog.Title = '导出 RimeTune 配置迁移包 (.zip)'
$dialog.Filter = 'ZIP 配置迁移包 (*.zip)|*.zip'
$dialog.FileName = '{}'
$dialog.DefaultExt = 'zip'
$form = New-Object System.Windows.Forms.Form
$form.TopMost = $true
if ($dialog.ShowDialog($form) -eq [System.Windows.Forms.DialogResult]::OK) {{
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($dialog.FileName)
    Write-Output ([System.BitConverter]::ToString($bytes) -replace '-','')
}}
"#,
            default_name
        );
        return run_ps_dialog(&script);
    }

    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "POSIX path of (choose file name with prompt \"导出 RimeTune 配置迁移包 (.zip)\" default name \"{}\")",
            default_name
        );
        let output = std::process::Command::new("osascript")
            .args(["-e", &script])
            .output()
            .map_err(|e| format!("启动保存对话框失败: {}", e))?;
        if !output.status.success() {
            return Ok(None);
        }
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if path.is_empty() {
            Ok(None)
        } else if !path.to_ascii_lowercase().ends_with(".zip") {
            Ok(Some(format!("{}.zip", path)))
        } else {
            Ok(Some(path))
        }
    }

    #[cfg(target_os = "linux")]
    {
        let output = std::process::Command::new("zenity")
            .args([
                "--file-selection",
                "--save",
                "--confirm-overwrite",
                "--title=导出 RimeTune 配置迁移包 (.zip)",
                &format!("--filename={}", default_name),
                "--file-filter=ZIP 配置迁移包 | *.zip",
            ])
            .output()
            .map_err(|e| format!("启动保存对话框失败（请确认已安装 zenity）: {}", e))?;
        if !output.status.success() {
            return Ok(None);
        }
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if path.is_empty() {
            Ok(None)
        } else if !path.to_ascii_lowercase().ends_with(".zip") {
            Ok(Some(format!("{}.zip", path)))
        } else {
            Ok(Some(path))
        }
    }
}

pub fn pick_import_bundle_path() -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    {
        let script = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$dialog = New-Object System.Windows.Forms.OpenFileDialog
$dialog.Title = '选择要导入的 RimeTune / WeaselTune 配置迁移包 (.zip)'
$dialog.Filter = 'ZIP 配置迁移包 (*.zip)|*.zip|所有文件 (*.*)|*.*'
$dialog.Multiselect = $false
$form = New-Object System.Windows.Forms.Form
$form.TopMost = $true
if ($dialog.ShowDialog($form) -eq [System.Windows.Forms.DialogResult]::OK) {
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($dialog.FileName)
    Write-Output ([System.BitConverter]::ToString($bytes) -replace '-','')
}
"#;
        return run_ps_dialog(script);
    }

    #[cfg(target_os = "macos")]
    {
        let script = "POSIX path of (choose file with prompt \"选择要导入的 RimeTune / WeaselTune 配置迁移包 (.zip)\" of type {\"zip\", \"public.zip-archive\"})";
        let output = std::process::Command::new("osascript")
            .args(["-e", script])
            .output()
            .map_err(|e| format!("启动文件选择对话框失败: {}", e))?;
        if !output.status.success() {
            return Ok(None);
        }
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if path.is_empty() {
            Ok(None)
        } else {
            Ok(Some(path))
        }
    }

    #[cfg(target_os = "linux")]
    {
        let output = std::process::Command::new("zenity")
            .args([
                "--file-selection",
                "--title=选择要导入的 RimeTune / WeaselTune 配置迁移包 (.zip)",
                "--file-filter=ZIP 配置迁移包 | *.zip",
            ])
            .output()
            .map_err(|e| format!("启动文件选择对话框失败（请确认已安装 zenity）: {}", e))?;
        if !output.status.success() {
            return Ok(None);
        }
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if path.is_empty() {
            Ok(None)
        } else {
            Ok(Some(path))
        }
    }
}
