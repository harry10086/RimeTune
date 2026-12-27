use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[cfg(windows)]
use winreg::enums::*;
#[cfg(windows)]
use winreg::RegKey;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GrammarModelItem {
    pub name: String,
    pub filename: String,
    pub size_bytes: u64,
    pub size_formatted: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct EnvironmentStatus {
    pub platform: String,
    pub host_id: String,
    pub host_name: String,
    pub host_display_name: String,
    pub custom_filename: String,
    pub weasel_installed: bool,
    pub weasel_version: String,
    pub weasel_root: String,
    pub deployer_path: String,
    pub rime_user_dir: String,
    pub is_rime_ice_detected: bool,
    pub active_schema_id: String,
    pub active_schema_name: String,
    pub patch_files_found: Vec<String>,
    pub total_phrases_count: usize,
    pub recommended_phrase_file: String,
    pub is_double_pinyin: bool,
    pub available_grammar_models: Vec<GrammarModelItem>,
    pub is_lua_available: bool,
    pub is_octagram_available: bool,
    pub is_opencc_available: bool,
    pub linux_pkg_manager: String,
    pub linux_install_command: String,
}

pub fn detect_weasel_paths() -> (Option<String>, Option<String>, Option<String>) {
    let mut weasel_root: Option<String> = None;
    let mut user_dir: Option<String> = None;

    #[cfg(windows)]
    {
        let subkeys = [
            (HKEY_CURRENT_USER, r"Software\Rime\Weasel"),
            (HKEY_LOCAL_MACHINE, r"Software\WOW6432Node\Rime\Weasel"),
            (HKEY_LOCAL_MACHINE, r"Software\Rime\Weasel"),
        ];

        for (hkey, subkey) in &subkeys {
            if let Ok(key) = RegKey::predef(*hkey).open_subkey(subkey) {
                if weasel_root.is_none() {
                    if let Ok(val) = key.get_value::<String, _>("WeaselRoot") {
                        if !val.trim().is_empty() && Path::new(&val).exists() {
                            weasel_root = Some(val);
                        }
                    }
                }
                if weasel_root.is_none() {
                    if let Ok(val) = key.get_value::<String, _>("InstallDir") {
                        if !val.trim().is_empty() && Path::new(&val).exists() {
                            weasel_root = Some(val);
                        }
                    }
                }
                if user_dir.is_none() {
                    if let Ok(val) = key.get_value::<String, _>("RimeUserDir") {
                        if !val.trim().is_empty() && Path::new(&val).exists() {
                            user_dir = Some(val);
                        }
                    }
                }
            }
        }

        if user_dir.is_none() {
            if let Ok(appdata) = std::env::var("APPDATA") {
                let p = PathBuf::from(appdata).join("Rime");
                if p.exists() {
                    user_dir = Some(p.to_string_lossy().to_string());
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let rime_dir = PathBuf::from(&home).join("Library/Rime");
            if rime_dir.exists() {
                user_dir = Some(rime_dir.to_string_lossy().to_string());
            }
        }
        let squirrel_app = Path::new("/Library/Input Methods/Squirrel.app");
        if squirrel_app.exists() {
            weasel_root = Some(squirrel_app.to_string_lossy().to_string());
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let candidates = [
                PathBuf::from(&home).join(".local/share/fcitx5/rime"),
                PathBuf::from(&home).join(".config/fcitx5/rime"),
                PathBuf::from(&home).join(".config/ibus/rime"),
                PathBuf::from(&home).join(".local/share/rime"),
                PathBuf::from(&home).join(".config/rime"),
            ];
            for c in &candidates {
                if c.exists() {
                    user_dir = Some(c.to_string_lossy().to_string());
                    break;
                }
            }
            if user_dir.is_none() {
                user_dir = Some(PathBuf::from(&home).join(".local/share/fcitx5/rime").to_string_lossy().to_string());
            }
        }
    }

    let mut deployer: Option<String> = None;

    #[cfg(windows)]
    {
        if let Some(ref root) = weasel_root {
            let p = PathBuf::from(root).join("WeaselDeployer.exe");
            if p.exists() {
                deployer = Some(p.to_string_lossy().to_string());
            }
        }

        if deployer.is_none() {
            let candidates = [
                r"C:\Program Files\Rime\weasel-0.18.0\WeaselDeployer.exe",
                r"C:\Program Files\Rime\weasel-0.17.4\WeaselDeployer.exe",
                r"C:\Program Files\Rime\weasel-0.17.0\WeaselDeployer.exe",
                r"C:\Program Files\Rime\weasel-0.16.3\WeaselDeployer.exe",
                r"C:\Program Files\Rime\weasel-0.16.2\WeaselDeployer.exe",
                r"C:\Program Files\Rime\weasel-0.16.1\WeaselDeployer.exe",
                r"C:\Program Files\Rime\weasel-0.16.0\WeaselDeployer.exe",
                r"C:\Program Files (x86)\Rime\weasel-0.16.3\WeaselDeployer.exe",
                r"C:\Program Files (x86)\Rime\weasel-0.16.2\WeaselDeployer.exe",
                r"C:\Program Files (x86)\Rime\weasel-0.16.1\WeaselDeployer.exe",
                r"C:\Program Files (x86)\Rime\weasel-0.16.0\WeaselDeployer.exe",
                r"C:\Program Files\Rime\WeaselDeployer.exe",
                r"C:\Program Files (x86)\Rime\WeaselDeployer.exe",
            ];
            for c in &candidates {
                if Path::new(c).exists() {
                    deployer = Some(c.to_string());
                    if weasel_root.is_none() {
                        if let Some(parent) = Path::new(c).parent() {
                            weasel_root = Some(parent.to_string_lossy().to_string());
                        }
                    }
                    break;
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let squirrel_bin = Path::new("/Library/Input Methods/Squirrel.app/Contents/MacOS/Squirrel");
        if squirrel_bin.exists() {
            deployer = Some(squirrel_bin.to_string_lossy().to_string());
        }
    }

    #[cfg(target_os = "linux")]
    {
        for bin in &["/usr/bin/rime_deployer", "/usr/bin/fcitx5-remote"] {
            if Path::new(bin).exists() {
                deployer = Some(bin.to_string());
                break;
            }
        }
    }

    (weasel_root, user_dir, deployer)
}

pub fn inspect_environment() -> EnvironmentStatus {
    let (weasel_root_opt, user_dir_opt, deployer_opt) = detect_weasel_paths();
    let weasel_installed = deployer_opt.is_some();
    let weasel_root = weasel_root_opt.clone().unwrap_or_default();
    let deployer_path = deployer_opt.unwrap_or_default();
    let rime_user_dir = user_dir_opt.unwrap_or_else(|| {
        #[cfg(windows)]
        {
            std::env::var("APPDATA")
                .map(|a| PathBuf::from(a).join("Rime").to_string_lossy().to_string())
                .unwrap_or_default()
        }
        #[cfg(target_os = "macos")]
        {
            std::env::var("HOME")
                .map(|h| PathBuf::from(h).join("Library/Rime").to_string_lossy().to_string())
                .unwrap_or_default()
        }
        #[cfg(target_os = "linux")]
        {
            std::env::var("HOME")
                .map(|h| PathBuf::from(h).join(".local/share/fcitx5/rime").to_string_lossy().to_string())
                .unwrap_or_default()
        }
        #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
        {
            String::new()
        }
    });

    #[cfg(windows)]
    let platform = "windows".to_string();
    #[cfg(target_os = "macos")]
    let platform = "macos".to_string();
    #[cfg(target_os = "linux")]
    let platform = "linux".to_string();
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let platform = "unknown".to_string();

    #[cfg(windows)]
    let (host_id, host_name, host_display_name, custom_filename) = (
        "weasel".to_string(),
        "小狼毫 (Weasel)".to_string(),
        "小狼毫".to_string(),
        "weasel.custom.yaml".to_string(),
    );

    #[cfg(target_os = "macos")]
    let (host_id, host_name, host_display_name, custom_filename) = (
        "squirrel".to_string(),
        "鼠须管 (Squirrel)".to_string(),
        "鼠须管".to_string(),
        "squirrel.custom.yaml".to_string(),
    );

    #[cfg(target_os = "linux")]
    let (host_id, host_name, host_display_name, custom_filename) = {
        let is_user_dir_ibus = rime_user_dir.contains("ibus");
        let is_user_dir_fcitx5 = rime_user_dir.contains("fcitx5");

        let (is_ibus, is_fcitx5) = if is_user_dir_ibus {
            (true, false)
        } else if is_user_dir_fcitx5 {
            (false, true)
        } else {
            // 用户目录无显式标识时，优先检测当前正在运行的输入法守护进程
            let is_fcitx5_running = Path::new("/usr/bin/fcitx5-remote").exists()
                && std::process::Command::new("pgrep").arg("-x").arg("fcitx5").output().map(|o| o.status.success()).unwrap_or(false);
            let is_ibus_running = Path::new("/usr/bin/ibus").exists()
                && std::process::Command::new("pgrep").arg("-x").arg("ibus-daemon").output().map(|o| o.status.success()).unwrap_or(false);

            if is_fcitx5_running {
                (false, true)
            } else if is_ibus_running {
                (true, false)
            } else if Path::new("/usr/bin/fcitx5").exists() || Path::new("/usr/bin/fcitx5-remote").exists() {
                (false, true)
            } else if Path::new("/usr/bin/ibus").exists() {
                (true, false)
            } else {
                (false, false)
            }
        };

        if is_ibus {
            (
                "ibus".to_string(),
                "IBus-Rime".to_string(),
                "IBus-Rime".to_string(),
                "default.custom.yaml".to_string(),
            )
        } else if is_fcitx5 {
            (
                "fcitx5".to_string(),
                "Fcitx5-Rime".to_string(),
                "Fcitx5-Rime".to_string(),
                "default.custom.yaml".to_string(),
            )
        } else {
            (
                "rime".to_string(),
                "中州韵 (Rime)".to_string(),
                "中州韵".to_string(),
                "default.custom.yaml".to_string(),
            )
        }
    };

    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let (host_id, host_name, host_display_name, custom_filename) = (
        "rime".to_string(),
        "中州韵 (Rime)".to_string(),
        "中州韵".to_string(),
        "default.custom.yaml".to_string(),
    );

    let mut weasel_version = String::new();
    if !weasel_root.is_empty() {
        let p = Path::new(&weasel_root);
        if let Some(fname) = p.file_name() {
            let s = fname.to_string_lossy();
            if s.starts_with("weasel-") {
                weasel_version = s.replace("weasel-", "");
            }
        }
    }
    if weasel_version.is_empty() && weasel_installed {
        #[cfg(windows)]
        {
            weasel_version = "0.17.x".to_string();
        }
        #[cfg(target_os = "macos")]
        {
            weasel_version = "Squirrel".to_string();
        }
        #[cfg(target_os = "linux")]
        {
            weasel_version = host_display_name.clone();
        }
    }

    let user_path = Path::new(&rime_user_dir);

    // 收集所有可能的数据与方案目录（用户目录 + 宿主共享程序目录）
    let mut data_dirs = vec![user_path.to_path_buf()];
    if let Some(ref wr) = weasel_root_opt {
        let p = Path::new(wr).join("data");
        if p.exists() && !data_dirs.contains(&p) {
            data_dirs.push(p);
        }
    }
    #[cfg(target_os = "linux")]
    {
        for dir in &["/usr/share/rime-data", "/usr/local/share/rime-data", "/usr/share/rime"] {
            let p = PathBuf::from(dir);
            if p.exists() && !data_dirs.contains(&p) {
                data_dirs.push(p);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let p = PathBuf::from("/Library/Input Methods/Squirrel.app/Contents/SharedSupport");
        if p.exists() && !data_dirs.contains(&p) {
            data_dirs.push(p);
        }
    }
    #[cfg(windows)]
    {
        for fallback in &[
            r"C:\Program Files\Rime\weasel-0.18.0\data",
            r"C:\Program Files\Rime\weasel-0.17.4\data",
            r"C:\Program Files\Rime\weasel-0.17.0\data",
            r"C:\Program Files\Rime\weasel\data",
            r"C:\Program Files (x86)\Rime\weasel\data",
        ] {
            let fb_path = PathBuf::from(fallback);
            if fb_path.exists() && !data_dirs.contains(&fb_path) {
                data_dirs.push(fb_path);
            }
        }
    }

    // 探测当前是否存在现代增强型方案 (雾凇/白霜/薄荷/万象)
    let is_rime_ice_detected = data_dirs.iter().any(|d| {
        d.join("rime_ice.schema.yaml").exists()
            || d.join("rime_frost.schema.yaml").exists()
            || d.join("rime_mint.schema.yaml").exists()
            || d.join("wanxiang.schema.yaml").exists()
    });

    // 查找已存在的 custom.yaml 补丁文件
    let mut patch_files_found = Vec::new();
    if user_path.exists() {
        if let Ok(entries) = std::fs::read_dir(user_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(name) = path.file_name() {
                    let s = name.to_string_lossy();
                    if s.ends_with(".custom.yaml") {
                        patch_files_found.push(s.to_string());
                    }
                }
            }
        }
    }

    // 探测当前激活的输入方案
    let mut detected_id_opt: Option<String> = None;

    // 0. 先尝试读取 default.custom.yaml 中的用户显式设定的 schema_list
    let mut custom_schema_list: Vec<String> = Vec::new();
    let default_custom = user_path.join("default.custom.yaml");
    if default_custom.exists() {
        if let Ok(content) = std::fs::read_to_string(&default_custom) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                if let Some(patch) = val.get("patch") {
                    if let Some(schema_list) = patch.get("schema_list").and_then(|l| l.as_sequence()) {
                        for item in schema_list {
                            if let Some(s) = item.get("schema").and_then(|s| s.as_str()) {
                                custom_schema_list.push(s.to_string());
                            }
                        }
                    } else if let Some(map) = patch.as_mapping() {
                        for (k, v) in map {
                            if let Some(k_str) = k.as_str() {
                                if k_str.contains("schema_list") && k_str.contains("@0") {
                                    if let Some(s) = v.get("schema").and_then(|s| s.as_str()) {
                                        custom_schema_list.push(s.to_string());
                                        break;
                                    } else if let Some(s) = v.as_str() {
                                        custom_schema_list.push(s.to_string());
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 1. 最高优先级：从 user.yaml 读取运行时真实激活的输入方案 (previously_selected_schema)
    let user_yaml = user_path.join("user.yaml");
    if user_yaml.exists() {
        if let Ok(content) = std::fs::read_to_string(&user_yaml) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                if let Some(prev) = val.get("var").and_then(|v| v.get("previously_selected_schema")).and_then(|s| s.as_str()) {
                    let trimmed = prev.trim();
                    if !trimmed.is_empty() {
                        let in_custom = custom_schema_list.is_empty() || custom_schema_list.iter().any(|id| id == trimmed);
                        if in_custom {
                            let exists = data_dirs.iter().any(|d| d.join(format!("{}.schema.yaml", trimmed)).exists());
                            if exists {
                                detected_id_opt = Some(trimmed.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. 其次从 default.custom.yaml 获取用户当前配置的第一方案
    if detected_id_opt.is_none() && !custom_schema_list.is_empty() {
        if let Some(first) = custom_schema_list.first() {
            detected_id_opt = Some(first.clone());
        }
    }

    // 2. 其次从 user_dir/default.yaml 获取默认第一方案
    if detected_id_opt.is_none() {
        let default_yaml = user_path.join("default.yaml");
        if default_yaml.exists() {
            if let Ok(content) = std::fs::read_to_string(&default_yaml) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                    if let Some(schema_list) = val.get("schema_list").and_then(|l| l.as_sequence()) {
                        if let Some(first) = schema_list.first() {
                            if let Some(schema) = first.get("schema").and_then(|s| s.as_str()) {
                                detected_id_opt = Some(schema.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    // 2.5 再次从 build/default.yaml（构建部署产物中的 schema_list 反映部署后的真实激活状态）
    if detected_id_opt.is_none() {
        let build_default = user_path.join("build").join("default.yaml");
        if build_default.exists() {
            if let Ok(content) = std::fs::read_to_string(&build_default) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                    if let Some(schema_list) = val.get("schema_list").and_then(|l| l.as_sequence()) {
                        if let Some(first) = schema_list.first() {
                            if let Some(schema) = first.get("schema").and_then(|s| s.as_str()) {
                                detected_id_opt = Some(schema.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    // 2.6 从系统预置 shared data_dirs 的 default.yaml 获取默认激活方案
    if detected_id_opt.is_none() {
        for dir in &data_dirs {
            let shared_default = dir.join("default.yaml");
            if shared_default.exists() {
                if let Ok(content) = std::fs::read_to_string(&shared_default) {
                    if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                        if let Some(schema_list) = val.get("schema_list").and_then(|l| l.as_sequence()) {
                            if let Some(first) = schema_list.first() {
                                if let Some(schema) = first.get("schema").and_then(|s| s.as_str()) {
                                    detected_id_opt = Some(schema.to_string());
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. 再次从用户目录直接存在的方案文件推断（排除反查辅码组件）
    if detected_id_opt.is_none() {
        if let Ok(entries) = std::fs::read_dir(user_path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    if let Some(fname) = p.file_name().and_then(|f| f.to_str()) {
                        if fname.ends_with(".schema.yaml") {
                            let id = fname.replace(".schema.yaml", "");
                            if id != "radical_pinyin" && id != "wanxiang_reverse" {
                                detected_id_opt = Some(id);
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    // 4. 再次从系统预置 shared data_dirs 直接存在的方案文件推断
    if detected_id_opt.is_none() {
        for dir in &data_dirs {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_file() {
                        if let Some(fname) = p.file_name().and_then(|f| f.to_str()) {
                            if fname.ends_with(".schema.yaml") {
                                let id = fname.replace(".schema.yaml", "");
                                if id != "radical_pinyin" && id != "wanxiang_reverse" {
                                    detected_id_opt = Some(id);
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            if detected_id_opt.is_some() {
                break;
            }
        }
    }

    // 兜底回退：官方标准经典朙月拼音 (luna_pinyin)
    let active_schema_id = detected_id_opt.unwrap_or_else(|| "luna_pinyin".to_string());

    // 解析方案展示名称：优先从目标方案文件读 schema/name
    let mut active_schema_name = String::new();
    for dir in &data_dirs {
        let schema_file = dir.join(format!("{}.schema.yaml", active_schema_id));
        if schema_file.exists() {
            if let Ok(content) = std::fs::read_to_string(&schema_file) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                    if let Some(n) = val.get("schema").and_then(|s| s.get("name")).and_then(|v| v.as_str()) {
                        active_schema_name = n.to_string();
                        break;
                    }
                }
            }
        }
    }

    if active_schema_name.is_empty() {
        active_schema_name = match active_schema_id.as_str() {
            "rime_frost" => "白霜拼音".to_string(),
            "rime_frost_double_pinyin" => "白霜·自然码双拼".to_string(),
            "rime_frost_double_pinyin_flypy" => "白霜·小鹤双拼".to_string(),
            "rime_frost_double_pinyin_mspy" => "白霜·微软双拼".to_string(),
            "rime_frost_double_pinyin_sogou" => "白霜·搜狗双拼".to_string(),
            "rime_frost_double_pinyin_ziguang" => "白霜·紫光双拼".to_string(),
            "rime_frost_double_pinyin_abc" => "白霜·智能ABC双拼".to_string(),
            "rime_frost_wubi86" => "白霜·五笔86".to_string(),
            "rime_frost_moqi_single_xh" => "白霜·墨奇音形".to_string(),
            "rime_mint" => "薄荷拼音".to_string(),
            "rime_mint_flypy" => "薄荷·小鹤双拼".to_string(),
            "wanxiang" => "万象拼音".to_string(),
            "wanxiang_t9" => "万象·九键拼音".to_string(),
            "wanxiang_t9i" => "万象·九键拼音i".to_string(),
            "wanxiang_english" => "万象·英文输入".to_string(),
            "rime_ice" => "雾凇拼音".to_string(),
            "double_pinyin_flypy" => "小鹤双拼".to_string(),
            "double_pinyin" => "自然码双拼".to_string(),
            "double_pinyin_mspy" => "微软双拼".to_string(),
            "melt_eng" => "英文输入".to_string(),
            "radical_pinyin" => "部件拆字".to_string(),
            "luna_pinyin" => "朙月拼音".to_string(),
            "luna_pinyin_simp" => "朙月拼音·简化字".to_string(),
            "luna_pinyin_fluency" => "朙月拼音·語句流".to_string(),
            "bopomofo" => "注音".to_string(),
            "bopomofo_tw" => "注音·臺灣正體".to_string(),
            "cangjie5" => "倉頡五代".to_string(),
            "stroke" => "五筆畫".to_string(),
            "terra_pinyin" => "地球拼音".to_string(),
            "wubi98_mint" => "五笔98·薄荷".to_string(),
            "wubi86_jidian" => "极点五笔86".to_string(),
            _ => active_schema_id.clone(),
        };
    }

    // 智能识别双拼方案与推荐的自定义短语文件
    let is_double_pinyin = crate::phrases::is_schema_double_pinyin(&active_schema_id, &rime_user_dir);
    let recommended_phrase_file = crate::phrases::get_recommended_phrase_file(&rime_user_dir, &active_schema_id);

    // 统计推荐短语文件的词条数（如果推荐文件不存在，万象方案优先回退 custom_phrase.dict.yaml，否则回退另一个 txt 文件）
    let mut recommended_phrase_file = recommended_phrase_file;
    let target_phrase_path = user_path.join(&recommended_phrase_file);
    let total_phrases_count = if target_phrase_path.exists() {
        crate::phrases::count_phrase_file_lines(&target_phrase_path)
    } else if active_schema_id.to_lowercase().contains("wanxiang")
        && user_path.join("custom_phrase.dict.yaml").exists()
    {
        recommended_phrase_file = "custom_phrase.dict.yaml".to_string();
        crate::phrases::count_phrase_file_lines(&user_path.join("custom_phrase.dict.yaml"))
    } else {
        let fallback_file = if recommended_phrase_file == "custom_phrase_double.txt" {
            "custom_phrase.txt"
        } else {
            "custom_phrase_double.txt"
        };
        crate::phrases::count_phrase_file_lines(&user_path.join(fallback_file))
    };

    let available_grammar_models = scan_grammar_models(&user_path);

    let (is_lua_available, is_octagram_available, is_opencc_available, linux_pkg_manager, linux_install_command) = {
        #[cfg(target_os = "linux")]
        {
            let plugin_dirs = [
                "/usr/lib64/rime-plugins",
                "/usr/lib/x86_64-linux-gnu/rime-plugins",
                "/usr/lib/rime-plugins",
                "/usr/local/lib/rime-plugins",
            ];
            let has_lua = plugin_dirs.iter().any(|d| Path::new(d).join("librime-lua.so").exists());
            let has_octa = plugin_dirs.iter().any(|d| Path::new(d).join("librime-octagram.so").exists());
            let has_opencc = Path::new("/usr/bin/opencc_dict").exists() || Path::new("/usr/local/bin/opencc_dict").exists();

            let (pkg_mgr, cmd) = if Path::new("/usr/bin/dnf").exists() {
                ("dnf".to_string(), "sudo dnf install -y librime-lua librime-octagram opencc opencc-tools".to_string())
            } else if Path::new("/usr/bin/apt-get").exists() || Path::new("/usr/bin/apt").exists() {
                ("apt".to_string(), "sudo apt update && sudo apt install -y librime-plugin-lua librime-plugin-octagram opencc".to_string())
            } else if Path::new("/usr/bin/pacman").exists() {
                ("pacman".to_string(), "sudo pacman -S --noconfirm librime-lua opencc".to_string())
            } else if Path::new("/usr/bin/zypper").exists() {
                ("zypper".to_string(), "sudo zypper install -y librime-lua librime-octagram opencc".to_string())
            } else {
                ("unknown".to_string(), "sudo dnf install -y librime-lua librime-octagram opencc opencc-tools".to_string())
            };

            (has_lua, has_octa, has_opencc, pkg_mgr, cmd)
        }
        #[cfg(not(target_os = "linux"))]
        {
            (true, true, true, String::new(), String::new())
        }
    };

    EnvironmentStatus {
        platform,
        host_id,
        host_name,
        host_display_name,
        custom_filename,
        weasel_installed,
        weasel_version,
        weasel_root,
        deployer_path,
        rime_user_dir,
        is_rime_ice_detected,
        active_schema_id,
        active_schema_name,
        patch_files_found,
        total_phrases_count,
        recommended_phrase_file,
        is_double_pinyin,
        available_grammar_models,
        is_lua_available,
        is_octagram_available,
        is_opencc_available,
        linux_pkg_manager,
        linux_install_command,
    }
}

pub fn scan_grammar_models(user_path: &Path) -> Vec<GrammarModelItem> {
    let mut models = Vec::new();
    if !user_path.exists() {
        return models;
    }

    if let Ok(entries) = std::fs::read_dir(user_path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                    if ext.eq_ignore_ascii_case("gram") {
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or_default().to_string();
                            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                            let size_formatted = if size_bytes >= 1024 * 1024 {
                                format!("{:.1} MB", size_bytes as f64 / (1024.0 * 1024.0))
                            } else if size_bytes >= 1024 {
                                format!("{:.1} KB", size_bytes as f64 / 1024.0)
                            } else {
                                format!("{} B", size_bytes)
                            };

                            models.push(GrammarModelItem {
                                name: stem.to_string(),
                                filename,
                                size_bytes,
                                size_formatted,
                            });
                        }
                    }
                }
            }
        }
    }

    // 排序：万象模型排前面，随后按名称字母排序
    models.sort_by(|a, b| {
        let a_wx = a.name.contains("wanxiang");
        let b_wx = b.name.contains("wanxiang");
        match (a_wx, b_wx) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.cmp(&b.name),
        }
    });

    models
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SystemAppItem {
    pub name: String,
    pub display_name: String,
    pub is_running: bool,
}

pub fn detect_system_applications() -> Vec<SystemAppItem> {
    let mut results: Vec<SystemAppItem> = Vec::new();
    let mut seen_names = std::collections::HashSet::new();

    #[cfg(target_os = "linux")]
    {
        let mut running_comms = std::collections::HashSet::new();
        if let Ok(entries) = std::fs::read_dir("/proc") {
            for entry in entries.flatten() {
                let fname = entry.file_name().to_string_lossy().to_string();
                if fname.chars().all(|c| c.is_ascii_digit()) {
                    let comm_path = entry.path().join("comm");
                    if let Ok(comm) = std::fs::read_to_string(comm_path) {
                        let c = comm.trim().to_string();
                        if !c.is_empty() {
                            running_comms.insert(c);
                        }
                    }
                }
            }
        }

        let mut desktop_dirs = vec![PathBuf::from("/usr/share/applications")];
        if let Ok(home) = std::env::var("HOME") {
            desktop_dirs.push(PathBuf::from(home).join(".local/share/applications"));
        }

        for d in &desktop_dirs {
            if !d.exists() { continue; }
            if let Ok(entries) = std::fs::read_dir(d) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("desktop") {
                        if let Ok(content) = std::fs::read_to_string(&path) {
                            if content.contains("NoDisplay=true") || !content.contains("Type=Application") {
                                continue;
                            }

                            let mut display_name = String::new();
                            let mut fallback_name = String::new();
                            let mut exec_cmd = String::new();
                            let mut wm_class = String::new();

                            for line in content.lines() {
                                let line = line.trim();
                                if line.starts_with("Name[zh_CN]=") {
                                    display_name = line.trim_start_matches("Name[zh_CN]=").trim().to_string();
                                } else if display_name.is_empty() && line.starts_with("Name=") {
                                    fallback_name = line.trim_start_matches("Name=").trim().to_string();
                                } else if line.starts_with("Exec=") && exec_cmd.is_empty() {
                                    let raw_exec = line.trim_start_matches("Exec=").trim();
                                    let token = raw_exec.split_whitespace().next().unwrap_or("");
                                    let clean_token = token.trim_matches(['\'', '"']);
                                    let bin_name = Path::new(clean_token).file_name().and_then(|f| f.to_str()).unwrap_or("");
                                    exec_cmd = bin_name.to_string();
                                } else if line.starts_with("StartupWMClass=") {
                                    wm_class = line.trim_start_matches("StartupWMClass=").trim().to_string();
                                }
                            }

                            let final_display = if !display_name.is_empty() {
                                display_name
                            } else if !fallback_name.is_empty() {
                                fallback_name
                            } else {
                                continue;
                            };

                            let app_identifier = if !wm_class.is_empty() {
                                wm_class.to_lowercase()
                            } else if !exec_cmd.is_empty() {
                                exec_cmd.clone()
                            } else {
                                path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string()
                            };

                            if app_identifier.is_empty() || seen_names.contains(&app_identifier) {
                                continue;
                            }
                            seen_names.insert(app_identifier.clone());

                            let is_running = running_comms.contains(&exec_cmd)
                                || running_comms.contains(&app_identifier)
                                || (!wm_class.is_empty() && running_comms.contains(&wm_class));

                            results.push(SystemAppItem {
                                name: app_identifier,
                                display_name: final_display,
                                is_running,
                            });
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        let mut running_processes = std::collections::HashSet::new();
        let mut console_processes: std::collections::HashMap<String, String> = std::collections::HashMap::new();

        let mut cmd = std::process::Command::new("tasklist");
        cmd.args(&["/FO", "CSV", "/NH"]);
        cmd.creation_flags(CREATE_NO_WINDOW);

        if let Ok(output) = cmd.output() {
            if let Ok(stdout) = String::from_utf8(output.stdout) {
                for line in stdout.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    // CSV 格式通常为: "Image Name","PID","Session Name","Session#","Mem Usage"
                    let tokens: Vec<String> = trimmed
                        .split("\",\"")
                        .map(|t| t.trim_matches('"').trim().to_string())
                        .collect();

                    if let Some(exe) = tokens.first() {
                        if !exe.is_empty() {
                            let exe_lower = exe.to_lowercase();
                            running_processes.insert(exe_lower.clone());

                            let is_console = tokens
                                .get(2)
                                .map(|s| s.eq_ignore_ascii_case("Console") || (!s.eq_ignore_ascii_case("Services") && s != "0"))
                                .unwrap_or(true);

                            if is_console && !console_processes.contains_key(&exe_lower) {
                                console_processes.insert(exe_lower, exe.clone());
                            }
                        }
                    }
                }
            }
        }

        let well_known_windows_apps = [
            ("windowsterminal.exe", "Windows 终端 (Terminal)"),
            ("cmd.exe", "命令提示符 (CMD)"),
            ("powershell.exe", "PowerShell 终端"),
            ("pwsh.exe", "PowerShell Core"),
            ("code.exe", "Visual Studio Code"),
            ("cursor.exe", "Cursor AI 编辑器"),
            ("zed.exe", "Zed 编辑器"),
            ("chrome.exe", "Google Chrome"),
            ("msedge.exe", "Microsoft Edge"),
            ("firefox.exe", "Mozilla Firefox"),
            ("notepad.exe", "Windows 记事本"),
            ("notepad++.exe", "Notepad++"),
            ("wechat.exe", "微信 (WeChat)"),
            ("wechatappex.exe", "微信小程序 (WeChat AppEx)"),
            ("qq.exe", "腾讯 QQ"),
            ("feishu.exe", "飞书 (Lark)"),
            ("dingtalk.exe", "钉钉 (DingTalk)"),
            ("obsidian.exe", "Obsidian 笔记"),
            ("typora.exe", "Typora Markdown"),
            ("idea64.exe", "IntelliJ IDEA"),
            ("pycharm64.exe", "PyCharm"),
            ("webstorm64.exe", "WebStorm"),
            ("goland64.exe", "GoLand"),
            ("clion64.exe", "CLion"),
            ("rider64.exe", "Rider"),
            ("devenv.exe", "Visual Studio IDE"),
            ("sublime_text.exe", "Sublime Text"),
            ("nvim-qt.exe", "Neovim GUI"),
            ("alacritty.exe", "Alacritty 终端"),
            ("wezterm-gui.exe", "WezTerm 终端"),
            ("tabby.exe", "Tabby 终端"),
            ("gitkraken.exe", "GitKraken"),
            ("sourcetree.exe", "SourceTree"),
            ("navicat.exe", "Navicat 数据库"),
            ("dbeaver.exe", "DBeaver 数据库"),
            ("postman.exe", "Postman API"),
            ("apifox.exe", "Apifox"),
            ("potplayer64.exe", "PotPlayer 播放器"),
            ("telegram.exe", "Telegram 聊天"),
            ("wps.exe", "WPS Office"),
            ("winword.exe", "Microsoft Word"),
            ("excel.exe", "Microsoft Excel"),
            ("powerpnt.exe", "Microsoft PowerPoint"),
            ("steam.exe", "Steam 客户端"),
            ("qqmusic.exe", "QQ 音乐"),
            ("cloudmusic.exe", "网易云音乐"),
        ];

        for (exe, label) in &well_known_windows_apps {
            let exe_lower = exe.to_lowercase();
            let is_running = running_processes.contains(&exe_lower);
            seen_names.insert(exe_lower.clone());
            results.push(SystemAppItem {
                name: exe.to_string(),
                display_name: label.to_string(),
                is_running,
            });
        }

        // 过滤常见的 Windows 底层系统与后台驱动服务进程，保留真实运行的桌面应用
        let system_ignore_set: std::collections::HashSet<&str> = [
            "system", "system idle process", "registry", "smss.exe", "csrss.exe", "wininit.exe",
            "winlogon.exe", "services.exe", "lsaiso.exe", "lsass.exe", "svchost.exe", "wudfhost.exe",
            "fontdrvhost.exe", "dwm.exe", "conhost.exe", "spoolsv.exe", "dashost.exe",
            "aggregatorhost.exe", "crashpad_handler.exe", "dllhost.exe", "sihost.exe",
            "taskhostw.exe", "runtimebroker.exe", "searchhost.exe", "searchindexer.exe",
            "shellexperiencehost.exe", "startmenuexperiencehost.exe", "ctfmon.exe", "explorer.exe",
            "securityhealthservice.exe", "securityhealthsystray.exe", "msmpeng.exe", "nissrv.exe",
            "wlanext.exe", "audiodg.exe", "smartscreen.exe", "wmiapsrv.exe", "wmiprvse.exe",
            "textinputhost.exe", "monotificationux.exe", "systemsettings.exe",
            "microsoftstartfeedprovider.exe", "tasklist.exe", "wslservice.exe", "sedsvc.exe",
            "applicationframehost.exe", "usermodereporting.exe", "lockapp.exe", "memory compression",
            "msedgewebview2.exe",
        ].iter().cloned().collect();

        // 将不在预设列表中、但正在用户桌面控制台运行的第三方应用进程动态加入
        for (exe_lower, orig_name) in console_processes {
            if seen_names.contains(&exe_lower) || system_ignore_set.contains(exe_lower.as_str()) {
                continue;
            }
            seen_names.insert(exe_lower);
            results.push(SystemAppItem {
                name: orig_name.clone(),
                display_name: orig_name,
                is_running: true,
            });
        }
    }

    #[cfg(target_os = "macos")]
    {
        // 1. 通过 macOS 原生无权限弹窗的 `lsappinfo list` 获取当前运行中的前台应用及其 Bundle ID
        let mut running_bundles: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        if let Ok(output) = std::process::Command::new("/usr/bin/lsappinfo").arg("list").output() {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                let mut cur_name = String::new();
                let mut cur_bundle = String::new();
                let mut cur_is_fg = false;

                let flush_entry = |name: &str, bundle: &str, is_fg: bool, map: &mut std::collections::HashMap<String, String>| {
                    if is_fg && !bundle.is_empty() && bundle != "[ NULL ]" {
                        map.entry(bundle.to_string()).or_insert_with(|| {
                            if name.is_empty() { bundle.to_string() } else { name.to_string() }
                        });
                    }
                };

                for line in text.lines() {
                    let trimmed = line.trim();
                    // 新条目头形如: 1) "Finder" ASN:0x0-0x1001:
                    if trimmed.contains(") \"") && trimmed.contains("ASN:") {
                        flush_entry(&cur_name, &cur_bundle, cur_is_fg, &mut running_bundles);
                        cur_name.clear();
                        cur_bundle.clear();
                        cur_is_fg = false;
                        if let Some(start) = trimmed.find('"') {
                            if let Some(end) = trimmed[start + 1..].find('"') {
                                cur_name = trimmed[start + 1..start + 1 + end].to_string();
                            }
                        }
                    } else if let Some(rest) = trimmed.strip_prefix("bundleID=") {
                        cur_bundle = rest.trim_matches('"').trim().to_string();
                    } else if trimmed.contains("type=\"Foreground\"") {
                        cur_is_fg = true;
                    }
                }
                flush_entry(&cur_name, &cur_bundle, cur_is_fg, &mut running_bundles);
            }
        }

        // 2. 常见内置中文友好名称映射表
        let well_known_mac_apps = [
            ("com.apple.Terminal", "Terminal 终端"),
            ("com.googlecode.iterm2", "iTerm2 终端"),
            ("com.microsoft.VSCode", "Visual Studio Code"),
            ("com.todesktop.230313mzl4w4u92", "Cursor AI 编辑器"),
            ("dev.zed.Zed", "Zed 编辑器"),
            ("com.google.Chrome", "Google Chrome"),
            ("org.mozilla.firefox", "Firefox 网页浏览器"),
            ("com.apple.Safari", "Safari 浏览器"),
            ("com.apple.TextEdit", "文本编辑 (TextEdit)"),
            ("com.tencent.xinWeChat", "微信 (WeChat)"),
            ("com.tencent.qq", "腾讯 QQ"),
            ("md.obsidian", "Obsidian 笔记"),
            ("com.electron.lark", "飞书 (Lark)"),
            ("com.alibaba.DingTalkMac", "钉钉 (DingTalk)"),
            ("org.alacritty", "Alacritty 终端"),
            ("net.kovidgoyal.kitty", "Kitty 终端"),
            ("com.github.wez.wezterm", "WezTerm 终端"),
            ("com.jetbrains.intellij", "IntelliJ IDEA"),
            ("com.jetbrains.pycharm", "PyCharm"),
            ("abnerworks.Typora", "Typora Markdown"),
        ];

        for (bundle_id, label) in &well_known_mac_apps {
            let is_running = running_bundles.contains_key(*bundle_id);
            seen_names.insert(bundle_id.to_string());
            results.push(SystemAppItem {
                name: bundle_id.to_string(),
                display_name: label.to_string(),
                is_running,
            });
        }

        // 3. 将其他正在运行的前台应用直接加入列表
        for (bundle_id, app_name) in &running_bundles {
            if !seen_names.contains(bundle_id) {
                seen_names.insert(bundle_id.clone());
                results.push(SystemAppItem {
                    name: bundle_id.clone(),
                    display_name: app_name.clone(),
                    is_running: true,
                });
            }
        }

        // 4. 扫描 macOS 标准应用程序目录中的 *.app，读取其 Info.plist 中的 CFBundleIdentifier
        let mut app_dirs: Vec<PathBuf> = vec![
            PathBuf::from("/Applications"),
            PathBuf::from("/System/Applications"),
            PathBuf::from("/System/Applications/Utilities"),
        ];
        if let Ok(home) = std::env::var("HOME") {
            app_dirs.push(PathBuf::from(home).join("Applications"));
        }

        for dir in &app_dirs {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("app") {
                        let plist = path.join("Contents").join("Info.plist");
                        if plist.exists() {
                            if let Ok(out) = std::process::Command::new("/usr/bin/plutil")
                                .args(["-extract", "CFBundleIdentifier", "raw", "-o", "-"])
                                .arg(&plist)
                                .output()
                            {
                                if out.status.success() {
                                    let bundle_id = String::from_utf8_lossy(&out.stdout).trim().to_string();
                                    if !bundle_id.is_empty() && !seen_names.contains(&bundle_id) {
                                        let display = path
                                            .file_stem()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or(&bundle_id)
                                            .to_string();
                                        let is_running = running_bundles.contains_key(&bundle_id);
                                        seen_names.insert(bundle_id.clone());
                                        results.push(SystemAppItem {
                                            name: bundle_id,
                                            display_name: display,
                                            is_running,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    results.sort_by(|a, b| b.is_running.cmp(&a.is_running).then_with(|| a.display_name.cmp(&b.display_name)));
    results
}

