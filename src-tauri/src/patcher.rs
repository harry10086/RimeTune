use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// 转义 YAML 双引号字符串，确保生成的 YAML 语法严格合法
pub fn yaml_escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

/// 校验生成的 YAML 补丁字符串合法性，防止非法语法导致输入法配置全量失效
pub fn validate_yaml(content: &str, file_name: &str) -> Result<(), String> {
    serde_yaml::from_str::<serde_yaml::Value>(content)
        .map_err(|e| format!("生成 {} 补丁失败，YAML 语法自检未通过: {}", file_name, e))?;
    Ok(())
}

/// 针对历史或外部补丁中的重复键（duplicate keys）进行安全平滑自愈，避免反序列化直接抛错
pub fn clean_duplicate_yaml_keys(raw: &str) -> String {
    let mut lines_rev: Vec<&str> = raw.lines().collect();
    lines_rev.reverse();
    let mut seen_keys = std::collections::HashSet::new();
    let mut result_lines = Vec::new();

    for line in lines_rev {
        let trimmed = line.trim();
        if !trimmed.starts_with('#') && trimmed.contains(':') {
            if let Some(colon_pos) = trimmed.find(':') {
                let key_part = trimmed[..colon_pos].trim();
                let indent = line.len() - line.trim_start().len();
                let scoped_key = format!("{}::{}", indent, key_part);
                if seen_keys.contains(&scoped_key) {
                    continue;
                }
                seen_keys.insert(scoped_key);
            }
        }
        result_lines.push(line);
    }
    result_lines.reverse();
    result_lines.join("\n")
}

/// 内置的打字统计 Lua 采集器源码（extras/input_stats.lua）
pub const INPUT_STATS_LUA_CONTENT: &str = include_str!("../../extras/input_stats.lua");

/// 确保用户的 Rime 用户目录下已安装 input_stats.lua
pub fn ensure_input_stats_lua_installed(user_dir: &str) -> Result<(), String> {
    let lua_dir = Path::new(user_dir).join("lua");
    if !lua_dir.exists() {
        fs::create_dir_all(&lua_dir).map_err(|e| format!("创建 lua 目录失败: {e}"))?;
    }
    let target_file = lua_dir.join("input_stats.lua");
    if !target_file.exists() {
        fs::write(&target_file, INPUT_STATS_LUA_CONTENT)
            .map_err(|e| format!("写入 input_stats.lua 失败: {e}"))?;
    }
    Ok(())
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ColorSchemeItem {
    pub id: String,
    pub name: String,
    pub author: String,
    pub color_format: Option<String>,
    pub back_color: String,
    pub text_color: String,
    pub label_color: String,
    pub candidate_text_color: String,
    pub hilited_text_color: String,
    pub hilited_back_color: String,
    pub hilited_candidate_text_color: Option<String>,
    pub hilited_candidate_back_color: Option<String>,
    pub hilited_comment_text_color: Option<String>,
    #[serde(default)]
    pub hilited_mark_color: Option<String>,
    #[serde(default)]
    pub shadow_color: Option<String>,
    pub border_color: String,
    pub comment_text_color: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WeaselStyleConfig {
    pub horizontal: bool,
    pub page_size: u32,
    pub color_scheme: String,
    pub color_scheme_dark: Option<String>,
    pub font_face: String,
    pub font_point: u32,
    pub comment_font_face: Option<String>,
    pub comment_font_point: Option<u32>,
    pub label_font_face: Option<String>,
    pub label_font_point: Option<u32>,
    pub corner_radius: u32,
    pub hilited_corner_radius: u32,
    pub border_width: u32,
    pub margin_x: u32,
    pub margin_y: u32,
    pub spacing: u32,
    pub candidate_spacing: u32,
    pub inline_preedit: bool,
    // 小狼毫核心系统专属选项
    pub display_tray_icon: bool,
    pub show_notifications: bool,
    pub global_ascii: bool,
    pub shadow_radius: u32,
    // 小狼毫 0.18+ 常用扩展渲染与交互字段（macOS/Linux 自动忽略）
    #[serde(default)]
    pub antialias_mode: Option<String>,
    #[serde(default)]
    pub label_format: Option<String>,
    #[serde(default)]
    pub mark_text: Option<String>,
    #[serde(default)]
    pub hover_type: Option<String>,
    #[serde(default)]
    pub paging_on_scroll: Option<bool>,
    #[serde(default)]
    pub ascii_tip_follow_cursor: Option<bool>,
    #[serde(default)]
    pub shadow_offset_x: Option<i32>,
    #[serde(default)]
    pub shadow_offset_y: Option<i32>,
    #[serde(default)]
    pub hilite_padding_x: Option<i32>,
    #[serde(default)]
    pub hilite_padding_y: Option<i32>,
}

impl Default for WeaselStyleConfig {
    fn default() -> Self {
        Self {
            horizontal: true,
            page_size: 5,
            color_scheme: "nord".to_string(),
            color_scheme_dark: Some("nord".to_string()),
            font_face: "Microsoft YaHei UI".to_string(),
            font_point: 14,
            comment_font_face: None,
            comment_font_point: Some(12),
            label_font_face: None,
            label_font_point: Some(12),
            corner_radius: 8,
            hilited_corner_radius: 4,
            border_width: 1,
            margin_x: 12,
            margin_y: 8,
            spacing: 10,
            candidate_spacing: 12,
            inline_preedit: true,
            display_tray_icon: false,
            show_notifications: true,
            global_ascii: false,
            shadow_radius: 0,
            antialias_mode: None,
            label_format: None,
            mark_text: None,
            hover_type: None,
            paging_on_scroll: None,
            ascii_tip_follow_cursor: None,
            shadow_offset_x: None,
            shadow_offset_y: None,
            hilite_padding_x: None,
            hilite_padding_y: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppOptionItem {
    pub app_name: String,
    pub ascii_mode: bool,
    pub inline_preedit: bool,
}

fn default_switcher_hotkeys() -> Vec<String> {
    vec!["Control+grave".to_string(), "F4".to_string()]
}

fn default_caps_lock() -> String {
    "clear".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KeyBindingsConfig {
    pub page_up_down_keys: Vec<String>, // 支持多选: "comma_period", "minus_equal", "bracket"
    #[serde(default = "default_caps_lock")]
    pub caps_lock: String,
    pub shift_l: String,
    pub shift_r: String,
    pub control_l: String,
    pub control_r: String,
    pub good_old_caps_lock: bool,
    #[serde(default = "default_switcher_hotkeys")]
    pub switcher_hotkeys: Vec<String>,
}

impl Default for KeyBindingsConfig {
    fn default() -> Self {
        Self {
            page_up_down_keys: vec!["comma_period".to_string(), "minus_equal".to_string()],
            caps_lock: "clear".to_string(),
            shift_l: "inline_ascii".to_string(),
            shift_r: "commit_code".to_string(),
            control_l: "noop".to_string(),
            control_r: "noop".to_string(),
            good_old_caps_lock: true,
            switcher_hotkeys: default_switcher_hotkeys(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FuzzyPinyinConfig {
    pub z_zh: bool,
    pub c_ch: bool,
    pub s_sh: bool,
    pub l_n: bool,
    pub f_h: bool,
    pub l_r: bool,
    pub an_ang: bool,
    pub en_eng: bool,
    pub in_ing: bool,
    pub ian_iang: bool,
    pub uan_uang: bool,
    pub common_typos: bool,
}

impl Default for FuzzyPinyinConfig {
    fn default() -> Self {
        Self {
            z_zh: false,
            c_ch: false,
            s_sh: false,
            l_n: false,
            f_h: false,
            l_r: false,
            an_ang: false,
            en_eng: false,
            in_ing: false,
            ian_iang: false,
            uan_uang: false,
            common_typos: true,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RimeIceToggles {
    pub emoji: bool,
    pub traditionalization: bool, // 简繁 (false: 简体, true: 繁体)
    pub full_shape: bool,         // 全半角 (false: 半角, true: 全角)
    pub ascii_punct: bool,        // 中英标点 (false: 中文标点, true: 英文标点)
    pub search_single_char: bool, // 词单字模式 (false: 词组优先, true: 单字优先)
    pub spelling_hints: bool,     // 候选词旁显示拼音/声调注释 (spelling_hints)
    pub dict_comment: bool,
    pub dict_comment_chinese_to_english: bool,
    #[serde(default)]
    pub dict_comment_chinese_to_japanese: bool,
    pub dict_comment_english_to_chinese: bool,
    pub dict_comment_max_defs: u32,
    pub dict_comment_max_length: u32,
    pub enable_radical_pinyin: bool,
    pub enable_melt_eng: bool,
    pub melt_eng_all_case: bool,
    pub enable_markdown: bool,
    // 词库与字表勾选
    pub dict_large_char: bool,   // 41448 大字表 (生僻字)
    pub dict_base: bool,         // 基础词库 (base)
    pub dict_ext: bool,          // 扩展词库 (ext)
    pub dict_tencent: bool,      // 腾讯词向量大词库 (tencent)
    pub dict_others: bool,       // 杂项诗词网络词 (others)
    pub enable_caps_word: bool,  // 大写字母直接参与拼音造词造句
    pub enable_number_word: bool,// 数字参与拼音造词 (如 5G网络、3D打印)
    pub enable_v_symbol: bool,   // v 模式符号映射
    // 现代跨方案专属功能开关 (白霜、薄荷、万象)
    pub chinese_english: bool,   // 候选词中英双语互译 (白霜 / 万象)
    pub mars: bool,              // 火星文切换 (白霜)
    pub chaifen: bool,           // 墨奇字根拆分实时提示 (白霜)
    pub pin_cand: bool,          // 常用高频候选置顶 (白霜)
    pub tone_display: bool,      // 输入编码实时声调全拼显示 (薄荷 / 万象)
    pub super_tips: bool,        // 超级提示模块 (万象)
    pub charset_filter: bool,    // 字符集通规/全集过滤 (万象)
    pub abbrev: bool,            // 公共简码模式 (万象)
    #[serde(default)]
    pub user_predict_mode: String, // 万象预测开关组: ""(跟随默认) / "off"(关闭预测) / "reorder"(上下文调频) / "post"(弹出预测)
    // 万象底层输入特性独立开关（仅作用于 wanxiang*.custom.yaml）
    #[serde(default = "default_true")]
    pub wx_enable_completion: bool,
    #[serde(default = "default_true")]
    pub wx_english_completion: bool,
    #[serde(default)]
    pub wx_english_spacing: String, // "" | "smart" | "off" | "before" | "after"
    #[serde(default = "default_true")]
    pub wx_slash_symbols: bool,
    #[serde(default = "default_true")]
    pub wx_partial_commit: bool,
    #[serde(default = "default_true")]
    pub wx_auto_phrase: bool,
    #[serde(default = "default_true")]
    pub wx_url_email_recognizer: bool,
    // Octagram 上下文语言模型 (万象拼音/雾凇/薄荷)
    pub enable_grammar: bool,
    pub grammar_model: String,
    pub grammar_collocation_max_length: u32,
    pub grammar_collocation_min_length: u32,
    // 打字统计 (input_stats.lua)
    #[serde(default)]
    pub enable_typing_stats: bool,
    // 候选词排序与置顶控制
    #[serde(default = "default_true")]
    pub enable_user_dict: bool,
    #[serde(default = "default_true")]
    pub enable_long_word_filter: bool,
    #[serde(default = "default_reduce_english_mode")]
    pub reduce_english_mode: String,
    #[serde(default)]
    pub pin_cand_rules: Vec<PinCandRule>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct PinCandRule {
    pub code: String,
    pub candidates: String,
}

fn default_reduce_english_mode() -> String {
    "custom".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SchemeFeatureItem {
    pub trigger: String,
    pub name: String,
    pub description: String,
    pub example: String,
    pub category: String, // "symbols", "lookup", "date_time", "tools", "markdown", "assist"
}

impl Default for RimeIceToggles {
    fn default() -> Self {
        Self {
            emoji: false, // 默认关闭
            traditionalization: false,
            full_shape: false,
            ascii_punct: false,
            search_single_char: false,
            spelling_hints: false,
            dict_comment: true,
            dict_comment_chinese_to_english: true,
            dict_comment_chinese_to_japanese: false,
            dict_comment_english_to_chinese: true,
            dict_comment_max_defs: 2,
            dict_comment_max_length: 50,
            enable_radical_pinyin: true,
            enable_melt_eng: true,
            melt_eng_all_case: false,
            enable_markdown: true,
            dict_large_char: false,
            dict_base: true,
            dict_ext: true,
            dict_tencent: true,
            dict_others: true,
            enable_caps_word: true,
            enable_number_word: true,
            enable_v_symbol: true,
            chinese_english: false,
            mars: false,
            chaifen: false,
            pin_cand: false,
            tone_display: false,
            super_tips: false,
            charset_filter: true,
            abbrev: true,
            user_predict_mode: String::new(),
            wx_enable_completion: true,
            wx_english_completion: true,
            wx_english_spacing: String::new(),
            wx_slash_symbols: true,
            wx_partial_commit: true,
            wx_auto_phrase: true,
            wx_url_email_recognizer: true,
            enable_grammar: false,
            grammar_model: String::new(),
            grammar_collocation_max_length: 6,
            grammar_collocation_min_length: 2,
            enable_typing_stats: false,
            enable_user_dict: true,
            enable_long_word_filter: true,
            reduce_english_mode: "custom".to_string(),
            pin_cand_rules: Vec::new(),
        }
    }
}

fn read_wanxiang_engine_toggles_from_patch(
    patch: &serde_yaml::Value,
    toggles: &mut RimeIceToggles,
) {
    if let Some(b) = lookup_yaml_flat_or_path(patch, "translator/enable_completion", &["translator", "enable_completion"]).and_then(|v| v.as_bool()) {
        toggles.wx_enable_completion = b;
    }
    if let Some(b) = lookup_yaml_flat_or_path(patch, "wanxiang_english/enable_completion", &["wanxiang_english", "enable_completion"]).and_then(|v| v.as_bool()) {
        toggles.wx_english_completion = b;
    }
    if let Some(s) = lookup_yaml_flat_or_path(patch, "wanxiang_english/english_spacing", &["wanxiang_english", "english_spacing"]).and_then(|v| v.as_str()) {
        toggles.wx_english_spacing = s.to_string();
    }
    if let Some(s) = lookup_yaml_flat_or_path(patch, "recognizer/patterns/punct", &["recognizer", "patterns", "punct"]).and_then(|v| v.as_str()) {
        if s.trim().is_empty() {
            toggles.wx_slash_symbols = false;
        }
    }
    if let Some(b) = lookup_yaml_flat_or_path(patch, "partial_commit/control_digits", &["partial_commit", "control_digits"]).and_then(|v| v.as_bool()) {
        toggles.wx_partial_commit = b;
    }
    if let Some(n) = lookup_yaml_flat_or_path(patch, "translator/core_word_length", &["translator", "core_word_length"]).and_then(|v| v.as_u64()) {
        if n == 0 {
            toggles.wx_auto_phrase = false;
        }
    } else if let Some(b) = lookup_yaml_flat_or_path(patch, "add_user_dict/enable_auto_phrase", &["add_user_dict", "enable_auto_phrase"]).and_then(|v| v.as_bool()) {
        if !b {
            toggles.wx_auto_phrase = false;
        }
    }
    if let Some(s) = lookup_yaml_flat_or_path(patch, "recognizer/patterns/url", &["recognizer", "patterns", "url"]).and_then(|v| v.as_str()) {
        if s.trim().is_empty() {
            toggles.wx_url_email_recognizer = false;
        }
    } else if let Some(s) = lookup_yaml_flat_or_path(patch, "recognizer/patterns/email", &["recognizer", "patterns", "email"]).and_then(|v| v.as_str()) {
        if s.trim().is_empty() {
            toggles.wx_url_email_recognizer = false;
        }
    }
}

fn append_wanxiang_engine_toggles_yaml(wx_yaml: &mut String, toggles: &RimeIceToggles) {
    let mut header_written = false;
    let mut ensure_header = |buf: &mut String| {
        if !header_written {
            buf.push_str("\n  # 万象底层输入特性开关\n");
            header_written = true;
        }
    };
    if !toggles.wx_enable_completion {
        ensure_header(wx_yaml);
        wx_yaml.push_str("  \"translator/enable_completion\": false\n");
    }
    if !toggles.wx_english_completion {
        ensure_header(wx_yaml);
        wx_yaml.push_str("  \"wanxiang_english/enable_completion\": false\n");
        wx_yaml.push_str("  \"wanxiang_mixedcode/enable_completion\": false\n");
    }
    let sp = toggles.wx_english_spacing.trim();
    if matches!(sp, "off" | "before" | "after") {
        ensure_header(wx_yaml);
        wx_yaml.push_str(&format!("  \"wanxiang_english/english_spacing\": \"{}\"\n", sp));
    }
    if !toggles.wx_slash_symbols {
        ensure_header(wx_yaml);
        wx_yaml.push_str("  \"speller/alphabet\": \"zyxwvutsrqponmlkjihgfedcbaZYXWVUTSRQPONMLKJIHGFEDCBA1234567890`;\\\\\"\n");
        wx_yaml.push_str("  \"speller/initials\": \"zyxwvutsrqponmlkjihgfedcbaZYXWVUTSRQPONMLKJIHGFEDCBA\"\n");
        wx_yaml.push_str("  \"recognizer/patterns/punct\": \"\"\n");
        wx_yaml.push_str("  \"recognizer/patterns/super_sym\": \"\"\n");
        wx_yaml.push_str("  \"recognizer/patterns/super_emoji\": \"\"\n");
        wx_yaml.push_str("  \"recognizer/patterns/super_sym_pre\": \"\"\n");
        wx_yaml.push_str("  \"recognizer/patterns/super_emoji_pre\": \"\"\n");
        wx_yaml.push_str("  \"recognizer/patterns/htj\": \"\"\n");
        wx_yaml.push_str("  \"recognizer/patterns/sjc\": \"\"\n");
    }
    if !toggles.wx_partial_commit {
        ensure_header(wx_yaml);
        wx_yaml.push_str("  \"partial_commit/control_digits\": false\n");
    }
    if !toggles.wx_auto_phrase {
        ensure_header(wx_yaml);
        wx_yaml.push_str("  \"translator/core_word_length\": 0\n");
        wx_yaml.push_str("  \"add_user_dict/enable_auto_phrase\": false\n");
    }
    if !toggles.wx_url_email_recognizer {
        ensure_header(wx_yaml);
        wx_yaml.push_str("  \"recognizer/patterns/url\": \"\"\n");
        wx_yaml.push_str("  \"recognizer/patterns/email\": \"\"\n");
    }
}

fn lookup_yaml_flat_or_path<'a>(
    root: &'a serde_yaml::Value,
    flat_key: &str,
    path: &[&str],
) -> Option<&'a serde_yaml::Value> {
    if let Some(v) = root.get(flat_key) {
        return Some(v);
    }
    let mut cur = root;
    for seg in path {
        cur = cur.get(*seg)?;
    }
    Some(cur)
}

fn parse_pin_cand_list(seq: &[serde_yaml::Value]) -> Vec<PinCandRule> {
    let mut rules = Vec::new();
    for item in seq {
        if let Some(raw) = item.as_str() {
            if let Some((code, candidates)) = raw.split_once('\t') {
                let code_trimmed = code.trim();
                let cands_trimmed = candidates.trim();
                if !code_trimmed.is_empty() {
                    rules.push(PinCandRule {
                        code: code_trimmed.to_string(),
                        candidates: cands_trimmed.to_string(),
                    });
                }
            }
        }
    }
    rules
}

fn detect_sorting_and_pin_from_val(
    root: &serde_yaml::Value,
    toggles: &mut RimeIceToggles,
    has_custom_pin: &mut bool,
    is_custom: bool,
) {
    if let Some(v) = lookup_yaml_flat_or_path(root, "translator/enable_user_dict", &["translator", "enable_user_dict"]) {
        if let Some(b) = v.as_bool() {
            toggles.enable_user_dict = b;
        }
    }
    if let Some(v) = lookup_yaml_flat_or_path(root, "long_word_filter/idx", &["long_word_filter", "idx"]) {
        if let Some(idx) = v.as_i64() {
            toggles.enable_long_word_filter = idx < 100;
        } else if let Some(idx) = v.as_u64() {
            toggles.enable_long_word_filter = idx < 100;
        }
    }
    if let Some(v) = lookup_yaml_flat_or_path(root, "reduce_english_filter/mode", &["reduce_english_filter", "mode"]) {
        if let Some(mode) = v.as_str() {
            let m = mode.trim();
            if matches!(m, "custom" | "all" | "none") {
                toggles.reduce_english_mode = m.to_string();
            }
        }
    }
    if let Some(serde_yaml::Value::Sequence(seq)) = root.get("pin_cand_filter") {
        if is_custom || !*has_custom_pin {
            toggles.pin_cand_rules = parse_pin_cand_list(seq);
            if is_custom {
                *has_custom_pin = true;
            }
        }
    }
}

fn append_sorting_and_pin_patch(
    yaml: &mut String,
    toggles: &RimeIceToggles,
    include_long_word_filter: bool,
    include_reduce_english_and_pin: bool,
) {
    yaml.push_str(&format!(
        "  \"translator/enable_user_dict\": {}\n",
        if toggles.enable_user_dict { "true" } else { "false" }
    ));
    if include_long_word_filter {
        if toggles.enable_long_word_filter {
            yaml.push_str("  \"long_word_filter/count\": 2\n");
            yaml.push_str("  \"long_word_filter/idx\": 4\n");
        } else {
            yaml.push_str("  \"long_word_filter/idx\": 9999\n");
        }
    }
    if include_reduce_english_and_pin {
        let mode = match toggles.reduce_english_mode.as_str() {
            "all" => "all",
            "none" => "none",
            _ => "custom",
        };
        yaml.push_str(&format!("  \"reduce_english_filter/mode\": {}\n", mode));
        let valid_rules: Vec<&PinCandRule> = toggles
            .pin_cand_rules
            .iter()
            .filter(|r| !r.code.trim().is_empty() && !r.candidates.trim().is_empty())
            .collect();
        if valid_rules.is_empty() {
            yaml.push_str("  \"pin_cand_filter\": []\n");
        } else {
            yaml.push_str("  \"pin_cand_filter\":\n");
            for rule in valid_rules {
                yaml.push_str(&format!(
                    "    - \"{}\\t{}\"\n",
                    yaml_escape_str(rule.code.trim()),
                    yaml_escape_str(rule.candidates.trim())
                ));
            }
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SchemaItem {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub description: String,
    pub file_path: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DictFileInfo {
    pub name: String,
    pub relative_path: String,
    pub full_path: String,
    pub size_kb: f64,
    pub description: String,
    pub is_user_dict: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct CustomDictItem {
    pub name: String,
    pub file_name: String,
    pub full_path: String,
    pub description: String,
    pub enabled: bool,
    pub size_kb: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SchemaDictMountItem {
    pub name: String,
    pub relative_path: String,
    pub description: String,
    pub enabled: bool,
    pub exists: bool,
    pub size_kb: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SchemaDictMountsInfo {
    pub schema_id: String,
    pub schema_name: String,
    pub primary_dict_file: String,
    pub primary_dict_path: String,
    pub primary_dict_exists: bool,
    pub mounted_tables: Vec<SchemaDictMountItem>,
    pub is_ice_extended_managed: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct CustomPunctRule {
    pub key: String,
    #[serde(default)]
    pub half_shape: String,
    #[serde(default)]
    pub full_shape: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct CustomLuaScriptItem {
    pub name: String,
    pub file_name: String,
    pub full_path: String,
    #[serde(default = "default_lua_component_type")]
    pub component_type: String, // "translator" | "filter" | "processor" | "segmentor"
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub size_kb: f64,
}

fn default_lua_component_type() -> String {
    "translator".to_string()
}

fn default_shi_emoji_tier() -> String {
    "general".to_string()
}

fn default_shi_emoji_skin() -> String {
    "default".to_string()
}

fn default_shi_emoji_gender() -> String {
    "neutral".to_string()
}

fn default_shi_emoji_default_state() -> String {
    "remember".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ShiEmojiConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_shi_emoji_default_state")]
    pub default_state: String, // "remember" | "on" | "off"
    #[serde(default = "default_shi_emoji_tier")]
    pub tier: String, // "strict" | "general" | "divergent"
    #[serde(default)]
    pub zero_key: bool,
    #[serde(default)]
    pub emoji_only: bool,
    #[serde(default = "default_shi_emoji_skin")]
    pub skin: String, // "default" | "light" | "medium_light" | "medium" | "medium_dark" | "dark"
    #[serde(default = "default_shi_emoji_gender")]
    pub gender: String, // "neutral" | "female" | "male"
    #[serde(default = "default_true")]
    pub adult: bool,
}

impl Default for ShiEmojiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            default_state: default_shi_emoji_default_state(),
            tier: default_shi_emoji_tier(),
            zero_key: false,
            emoji_only: false,
            skin: default_shi_emoji_skin(),
            gender: default_shi_emoji_gender(),
            adult: true,
        }
    }
}

fn normalize_shi_emoji_default_state(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "on" => "on",
        "off" => "off",
        _ => "remember",
    }
}

fn normalize_shi_emoji_tier(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "strict" => "strict",
        "divergent" => "divergent",
        _ => "general",
    }
}

fn normalize_shi_emoji_skin(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "light" => "light",
        "medium_light" => "medium_light",
        "medium" => "medium",
        "medium_dark" => "medium_dark",
        "dark" => "dark",
        _ => "default",
    }
}

fn normalize_shi_emoji_gender(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "female" => "female",
        "male" => "male",
        _ => "neutral",
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct CustomPatchesMetadata {
    #[serde(default)]
    punct_rules: Vec<CustomPunctRule>,
    #[serde(default)]
    lua_scripts: std::collections::HashMap<String, CustomLuaMeta>,
    #[serde(default)]
    shi_emoji: Option<ShiEmojiConfig>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct CustomLuaMeta {
    component_type: String,
    enabled: bool,
    description: String,
}

const CUSTOM_PATCHES_META_FILE: &str = "rimetune_custom_patches.json";
const LEGACY_CUSTOM_PATCHES_META_FILE: &str = "weaseltune_custom_patches.json";

fn load_custom_patches_meta(user_dir: &str) -> CustomPatchesMetadata {
    let base = Path::new(user_dir);
    for fname in &[CUSTOM_PATCHES_META_FILE, LEGACY_CUSTOM_PATCHES_META_FILE] {
        let meta_path = base.join(fname);
        if meta_path.exists() {
            if let Ok(raw) = fs::read_to_string(&meta_path) {
                if let Ok(meta) = serde_json::from_str::<CustomPatchesMetadata>(&raw) {
                    return meta;
                }
            }
        }
    }
    CustomPatchesMetadata::default()
}

fn save_custom_patches_meta(user_dir: &str, meta: &CustomPatchesMetadata) -> Result<(), String> {
    let meta_path = Path::new(user_dir).join(CUSTOM_PATCHES_META_FILE);
    let json = serde_json::to_string_pretty(meta)
        .map_err(|e| format!("序列化自定义补丁元数据失败: {}", e))?;
    fs::write(&meta_path, json)
        .map_err(|e| format!("保存自定义补丁元数据失败: {}", e))?;
    Ok(())
}

/// 校验并清理自定义 Lua 脚本名，仅允许 ASCII 字母、数字、下划线、短横线
pub fn sanitize_lua_script_name(raw: &str) -> Result<String, String> {
    let stem = raw
        .trim()
        .trim_end_matches(".lua")
        .trim_end_matches(".LUA")
        .trim();
    if stem.is_empty() {
        return Err("脚本名称不能为空".to_string());
    }
    if !stem
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err("脚本名称仅支持英文字母、数字、下划线(_)和短横线(-)".to_string());
    }
    if stem.starts_with('.') || stem.contains("..") {
        return Err("脚本名称不合法".to_string());
    }
    Ok(stem.to_string())
}

fn normalize_lua_component_type(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "translator" | "filter" | "processor" | "segmentor" => raw.trim().to_ascii_lowercase(),
        _ => "translator".to_string(),
    }
}

/// 从 Lua 文件开头提取首条注释作为描述
fn extract_lua_description(path: &Path) -> String {
    if let Ok(content) = fs::read_to_string(path) {
        for line in content.lines().take(5) {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("--") {
                let desc = rest.trim().trim_start_matches('-').trim();
                if !desc.is_empty() {
                    return desc.chars().take(80).collect();
                }
            } else if !trimmed.is_empty() {
                break;
            }
        }
    }
    String::new()
}

/// 扫描用户目录下 lua/custom/*.lua 与挂载状态
pub fn scan_custom_lua_scripts(user_dir: &str) -> Vec<CustomLuaScriptItem> {
    let u_path = Path::new(user_dir);
    let custom_lua_dir = u_path.join("lua").join("custom");
    let meta = load_custom_patches_meta(user_dir);
    let mut items = Vec::new();

    if custom_lua_dir.exists() {
        if let Ok(entries) = fs::read_dir(&custom_lua_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let fname = path
                    .file_name()
                    .and_then(|f| f.to_str())
                    .unwrap_or_default();
                if !fname.to_ascii_lowercase().ends_with(".lua") {
                    continue;
                }
                let stem = fname[..fname.len() - 4].to_string();
                let size_kb = entry
                    .metadata()
                    .map(|m| ((m.len() as f64) / 1024.0 * 10.0).round() / 10.0)
                    .unwrap_or(0.0);

                let (component_type, enabled, description) = if let Some(m) = meta.lua_scripts.get(&stem) {
                    let desc = if m.description.trim().is_empty() {
                        extract_lua_description(&path)
                    } else {
                        m.description.clone()
                    };
                    (normalize_lua_component_type(&m.component_type), m.enabled, desc)
                } else {
                    ("translator".to_string(), false, extract_lua_description(&path))
                };

                items.push(CustomLuaScriptItem {
                    name: stem,
                    file_name: fname.to_string(),
                    full_path: path.to_string_lossy().to_string(),
                    component_type,
                    enabled,
                    description,
                    size_kb,
                });
            }
        }
    }

    items.sort_by(|a, b| a.name.cmp(&b.name));
    items
}

pub fn read_custom_lua_script(user_dir: &str, file_name: &str) -> Result<String, String> {
    let stem = sanitize_lua_script_name(file_name)?;
    let path = Path::new(user_dir)
        .join("lua")
        .join("custom")
        .join(format!("{}.lua", stem));
    fs::read_to_string(&path).map_err(|e| format!("读取 Lua 脚本失败: {}", e))
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct LuaValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// 词法级校验 Lua 脚本语法与 Rime 组件规范（无需依赖外部 lua 解释器）
pub fn validate_lua_script(content: &str, component_type: &str) -> LuaValidationResult {
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    if content.trim().is_empty() {
        errors.push("脚本内容不能为空".to_string());
        return LuaValidationResult {
            valid: false,
            errors,
            warnings,
        };
    }

    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut line = 1usize;

    let mut delim_stack: Vec<(u8, usize)> = Vec::new();
    let mut block_stack: Vec<(&'static str, &'static str, usize)> = Vec::new();
    let mut pending_loop_do = false;
    let mut code_tokens: Vec<(String, usize, usize)> = Vec::new();

    let match_long_open = |pos: usize| -> Option<(usize, usize)> {
        if pos >= len || bytes[pos] != b'[' {
            return None;
        }
        let mut j = pos + 1;
        while j < len && bytes[j] == b'=' {
            j += 1;
        }
        if j < len && bytes[j] == b'[' {
            Some((j - pos - 1, j + 1))
        } else {
            None
        }
    };

    while i < len {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if b == b' ' || b == b'\t' || b == b'\r' {
            i += 1;
            continue;
        }

        // 注释 `--` 或长注释 `--[=*[...]=*]`
        if b == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
            if let Some((eq_count, body_start)) = match_long_open(i + 2) {
                let start_line = line;
                let close_pat = format!("]{}]", "=".repeat(eq_count));
                let close_bytes = close_pat.as_bytes();
                let mut j = body_start;
                let mut found = false;
                while j + close_bytes.len() <= len {
                    if bytes[j] == b'\n' {
                        line += 1;
                    }
                    if &bytes[j..j + close_bytes.len()] == close_bytes {
                        i = j + close_bytes.len();
                        found = true;
                        break;
                    }
                    j += 1;
                }
                if !found {
                    errors.push(format!("第 {} 行：多行注释未闭合（缺少 {}）", start_line, close_pat));
                    break;
                }
            } else {
                while i < len && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            continue;
        }

        // 长字符串 `[=*[...]=*]`
        if b == b'[' {
            if let Some((eq_count, body_start)) = match_long_open(i) {
                let start_line = line;
                let close_pat = format!("]{}]", "=".repeat(eq_count));
                let close_bytes = close_pat.as_bytes();
                let mut j = body_start;
                let mut found = false;
                while j + close_bytes.len() <= len {
                    if bytes[j] == b'\n' {
                        line += 1;
                    }
                    if &bytes[j..j + close_bytes.len()] == close_bytes {
                        i = j + close_bytes.len();
                        found = true;
                        break;
                    }
                    j += 1;
                }
                if !found {
                    errors.push(format!("第 {} 行：多行字符串未闭合（缺少 {}）", start_line, close_pat));
                    break;
                }
                code_tokens.push(("<STR>".to_string(), start_line, block_stack.len()));
                continue;
            }
        }

        // 单/双引号字符串
        if b == b'\'' || b == b'"' {
            let quote = b;
            let start_line = line;
            i += 1;
            let mut closed = false;
            while i < len {
                let c = bytes[i];
                if c == b'\\' {
                    if i + 1 < len && bytes[i + 1] == b'\n' {
                        line += 1;
                    }
                    i += 2;
                    continue;
                }
                if c == quote {
                    i += 1;
                    closed = true;
                    break;
                }
                if c == b'\n' {
                    line += 1;
                    break;
                }
                i += 1;
            }
            if !closed {
                errors.push(format!(
                    "第 {} 行：字符串未闭合（缺少配对的 {}）",
                    start_line, quote as char
                ));
                if i >= len {
                    break;
                }
            }
            code_tokens.push(("<STR>".to_string(), start_line, block_stack.len()));
            continue;
        }

        // 括号配对检查
        if b == b'(' || b == b'{' || b == b'[' {
            let close = match b {
                b'(' => b')',
                b'{' => b'}',
                _ => b']',
            };
            delim_stack.push((close, line));
            code_tokens.push(((b as char).to_string(), line, block_stack.len()));
            i += 1;
            continue;
        }
        if b == b')' || b == b'}' || b == b']' {
            match delim_stack.pop() {
                Some((expected, _)) if expected == b => {}
                Some((expected, open_line)) => {
                    errors.push(format!(
                        "第 {} 行：括号不匹配，遇到 '{}' 但第 {} 行期待 '{}'",
                        line, b as char, open_line, expected as char
                    ));
                }
                None => {
                    errors.push(format!("第 {} 行：多余的闭合括号 '{}'", line, b as char));
                }
            }
            code_tokens.push(((b as char).to_string(), line, block_stack.len()));
            i += 1;
            continue;
        }

        // 标识符与关键字
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            let start_line = line;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &content[start..i];
            let prev_is_dot = code_tokens
                .last()
                .map(|(t, _, _)| t == "." || t == ":")
                .unwrap_or(false);

            if !prev_is_dot {
                match word {
                    "function" => block_stack.push(("end", "function", start_line)),
                    "if" => block_stack.push(("end", "if", start_line)),
                    "for" => {
                        block_stack.push(("end", "for", start_line));
                        pending_loop_do = true;
                    }
                    "while" => {
                        block_stack.push(("end", "while", start_line));
                        pending_loop_do = true;
                    }
                    "repeat" => block_stack.push(("until", "repeat", start_line)),
                    "do" => {
                        if pending_loop_do {
                            pending_loop_do = false;
                        } else {
                            block_stack.push(("end", "do", start_line));
                        }
                    }
                    "end" => match block_stack.pop() {
                        Some(("end", _, _)) => {}
                        Some((closer, kw, open_line)) => {
                            errors.push(format!(
                                "第 {} 行：遇到多余的 'end'（第 {} 行的 '{}' 应使用 '{}' 闭合）",
                                start_line, open_line, kw, closer
                            ));
                        }
                        None => {
                            errors.push(format!("第 {} 行：多余的 'end'，没有对应的块起始关键字", start_line));
                        }
                    },
                    "until" => match block_stack.pop() {
                        Some(("until", _, _)) => {}
                        Some((closer, kw, open_line)) => {
                            errors.push(format!(
                                "第 {} 行：遇到 'until'，但第 {} 行的 '{}' 应使用 '{}' 闭合",
                                start_line, open_line, kw, closer
                            ));
                        }
                        None => {
                            errors.push(format!("第 {} 行：多余的 'until'，没有对应的 'repeat'", start_line));
                        }
                    },
                    _ => {}
                }
            }

            code_tokens.push((word.to_string(), start_line, block_stack.len()));
            continue;
        }

        // 数字字面量
        if b.is_ascii_digit() {
            let start = i;
            let start_line = line;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.') {
                i += 1;
            }
            code_tokens.push((content[start..i].to_string(), start_line, block_stack.len()));
            continue;
        }

        let ch = content[i..].chars().next().unwrap();
        let ch_len = ch.len_utf8();
        if !ch.is_ascii() {
            errors.push(format!(
                "第 {} 行：代码区出现非法非 ASCII 字符 '{}'（中文内容请放在引号字符串或 -- 注释中）",
                line, ch
            ));
            if errors.len() >= 8 {
                break;
            }
        } else {
            code_tokens.push((ch.to_string(), line, block_stack.len()));
        }
        i += ch_len;
    }

    for (expected, open_line) in delim_stack.iter().rev() {
        errors.push(format!("第 {} 行：括号未闭合（缺少 '{}'）", open_line, *expected as char));
    }
    for (closer, kw, open_line) in block_stack.iter().rev() {
        errors.push(format!(
            "第 {} 行：'{}' 代码块未闭合（缺少 '{}'）",
            open_line, kw, closer
        ));
    }

    let top_return_idx = code_tokens
        .iter()
        .rposition(|(tok, _, depth)| tok == "return" && *depth == 0);
    match top_return_idx {
        None => {
            errors.push("缺少顶层 `return` 返回值：Rime 自定义 Lua 必须返回函数或模块表（如 `return M` 或 `return translator`）".to_string());
        }
        Some(idx) => {
            match code_tokens.get(idx + 1).map(|(t, _, _)| t.as_str()) {
                None => {
                    errors.push("顶层 `return` 后缺少要返回的函数或模块表".to_string());
                }
                Some("<STR>") | Some("nil") | Some("true") | Some("false") => {
                    errors.push("顶层 `return` 不能返回字符串/布尔/nil 字面量，必须返回函数或模块表".to_string());
                }
                Some(next) if next.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) => {
                    errors.push("顶层 `return` 不能返回数字字面量，必须返回函数或模块表".to_string());
                }
                _ => {}
            }
        }
    }

    let comp = normalize_lua_component_type(component_type);
    if comp == "translator" {
        if !content.contains("yield") || !content.contains("Candidate") {
            warnings.push("未检测到 `Candidate` / `yield` 调用，该翻译器可能不会产出候选词。".to_string());
        } else if !content.contains(".quality") {
            warnings.push("建议为候选词设置 `cand.quality = 100`，否则在雾凇/万象等方案下可能被排到候选列表末尾。".to_string());
        }
    } else if comp == "filter" && !content.contains("yield") {
        warnings.push("未检测到 `yield` 调用，Filter 必须遍历并 yield 候选词否则会清空全部候选。".to_string());
    }

    errors.truncate(10);
    LuaValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

pub fn save_custom_lua_script(
    user_dir: &str,
    name: &str,
    content: &str,
    component_type: &str,
    enabled: bool,
    description: &str,
) -> Result<CustomLuaScriptItem, String> {
    let stem = sanitize_lua_script_name(name)?;
    let comp = normalize_lua_component_type(component_type);

    let check = validate_lua_script(content, &comp);
    if !check.valid {
        return Err(format!("Lua 语法校验未通过：\n{}", check.errors.join("\n")));
    }

    let custom_lua_dir = Path::new(user_dir).join("lua").join("custom");
    fs::create_dir_all(&custom_lua_dir)
        .map_err(|e| format!("创建 lua/custom 目录失败: {}", e))?;

    let file_name = format!("{}.lua", stem);
    let target_path = custom_lua_dir.join(&file_name);
    fs::write(&target_path, content)
        .map_err(|e| format!("写入 Lua 脚本失败: {}", e))?;

    let size_kb = fs::metadata(&target_path)
        .map(|m| ((m.len() as f64) / 1024.0 * 10.0).round() / 10.0)
        .unwrap_or(0.0);
    let final_desc = if description.trim().is_empty() {
        extract_lua_description(&target_path)
    } else {
        description.trim().to_string()
    };

    let mut meta = load_custom_patches_meta(user_dir);
    meta.lua_scripts.insert(
        stem.clone(),
        CustomLuaMeta {
            component_type: comp.clone(),
            enabled,
            description: final_desc.clone(),
        },
    );
    save_custom_patches_meta(user_dir, &meta)?;

    Ok(CustomLuaScriptItem {
        name: stem,
        file_name,
        full_path: target_path.to_string_lossy().to_string(),
        component_type: comp,
        enabled,
        description: final_desc,
        size_kb,
    })
}

pub fn delete_custom_lua_script(user_dir: &str, file_name: &str) -> Result<(), String> {
    let stem = sanitize_lua_script_name(file_name)?;
    let target_path = Path::new(user_dir)
        .join("lua")
        .join("custom")
        .join(format!("{}.lua", stem));
    if target_path.exists() {
        fs::remove_file(&target_path).map_err(|e| format!("删除 Lua 脚本失败: {}", e))?;
    }
    let mut meta = load_custom_patches_meta(user_dir);
    meta.lua_scripts.remove(&stem);
    let _ = save_custom_patches_meta(user_dir, &meta);
    Ok(())
}

/// 从元数据和 default.custom.yaml 读取自定义标点映射规则
fn load_custom_punct_rules(user_dir: &str) -> Vec<CustomPunctRule> {
    let meta = load_custom_patches_meta(user_dir);
    if !meta.punct_rules.is_empty() {
        return meta.punct_rules;
    }

    let mut map: std::collections::BTreeMap<String, CustomPunctRule> =
        std::collections::BTreeMap::new();
    let default_custom = Path::new(user_dir).join("default.custom.yaml");
    if default_custom.exists() {
        if let Ok(content) = fs::read_to_string(&default_custom) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                if let Some(patch) = val.get("patch").and_then(|p| p.as_mapping()) {
                    for (k, v) in patch {
                        let Some(key_str) = k.as_str() else { continue };
                        if key_str == "punctuator/half_shape/+" || key_str == "punctuator/full_shape/+" {
                            let is_half = key_str.contains("half_shape");
                            if let Some(sub) = v.as_mapping() {
                                for (tk, tv) in sub {
                                    let Some(trigger) = tk.as_str() else { continue };
                                    if trigger.is_empty() { continue; }
                                    let rendered = if let Some(s) = tv.as_str() {
                                        s.to_string()
                                    } else if let Some(seq) = tv.as_sequence() {
                                        seq.iter().filter_map(|item| item.as_str()).collect::<Vec<_>>().join("|")
                                    } else { continue };
                                    let entry = map.entry(trigger.to_string()).or_insert_with(|| CustomPunctRule {
                                        key: trigger.to_string(),
                                        half_shape: String::new(),
                                        full_shape: String::new(),
                                        enabled: true,
                                    });
                                    if is_half { entry.half_shape = rendered; } else { entry.full_shape = rendered; }
                                }
                            }
                            continue;
                        }
                        let (is_half, trigger) = if let Some(t) = key_str.strip_prefix("punctuator/half_shape/") {
                            (true, t)
                        } else if let Some(t) = key_str.strip_prefix("punctuator/full_shape/") {
                            (false, t)
                        } else { continue };
                        if trigger.is_empty() { continue; }
                        let rendered = if let Some(s) = v.as_str() {
                            s.to_string()
                        } else if let Some(seq) = v.as_sequence() {
                            seq.iter().filter_map(|item| item.as_str()).collect::<Vec<_>>().join("|")
                        } else { continue };
                        let entry = map.entry(trigger.to_string()).or_insert_with(|| CustomPunctRule {
                            key: trigger.to_string(),
                            half_shape: String::new(),
                            full_shape: String::new(),
                            enabled: true,
                        });
                        if is_half { entry.half_shape = rendered; } else { entry.full_shape = rendered; }
                    }
                }
            }
        }
    }
    map.into_values().collect()
}

fn format_punct_yaml_value(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains('|') && trimmed.len() > 1 {
        let items: Vec<String> = trimmed
            .split('|')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| format!("\"{}\"", yaml_escape_str(s)))
            .collect();
        if items.len() > 1 {
            return format!("[{}]", items.join(", "));
        }
        if let Some(only) = items.first() {
            return only.clone();
        }
    }
    format!("\"{}\"", yaml_escape_str(trimmed))
}

pub fn build_custom_punct_yaml_block(rules: &[CustomPunctRule]) -> String {
    let mut half_map: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    let mut full_map: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();

    for rule in rules {
        if !rule.enabled { continue; }
        let k = rule.key.trim();
        if k.is_empty() { continue; }
        if !rule.half_shape.trim().is_empty() {
            half_map.insert(k.to_string(), rule.half_shape.trim().to_string());
        }
        if !rule.full_shape.trim().is_empty() {
            full_map.insert(k.to_string(), rule.full_shape.trim().to_string());
        }
    }

    if half_map.is_empty() && full_map.is_empty() {
        return String::new();
    }

    let mut out = String::from("\n  # 自定义标点映射补丁 (RimeTune)\n");
    if !half_map.is_empty() {
        out.push_str("  \"punctuator/half_shape/+\":\n");
        for (k, v) in &half_map {
            out.push_str(&format!("    \"{}\": {}\n", yaml_escape_str(k), format_punct_yaml_value(v)));
        }
    }
    if !full_map.is_empty() {
        out.push_str("  \"punctuator/full_shape/+\":\n");
        for (k, v) in &full_map {
            out.push_str(&format!("    \"{}\": {}\n", yaml_escape_str(k), format_punct_yaml_value(v)));
        }
    }
    out
}

/// 构建针对指定方案的完整 key_binder/bindings YAML 补丁片段：
/// 读取 build/<schema_id>.schema.yaml 展开后的完整绑定列表，移除未勾选的翻页键并置空 key_binder/import_preset
pub fn build_effective_page_keys_yaml(
    user_dir: &str,
    schema_id: &str,
    selected_keys: &[String],
) -> String {
    build_effective_page_keys_yaml_with_extras(user_dir, schema_id, selected_keys, &[])
}

pub fn build_effective_page_keys_yaml_with_extras(
    user_dir: &str,
    schema_id: &str,
    selected_keys: &[String],
    extra_bindings: &[(&str, &str, &str)],
) -> String {
    let has_bracket = selected_keys.iter().any(|k| k == "bracket");
    let mut select_char_header = String::new();
    if has_bracket {
        select_char_header.push_str("  \"key_binder/select_first_character\": \"\"\n");
        select_char_header.push_str("  \"key_binder/select_last_character\": \"\"\n");
    } else {
        select_char_header.push_str("  \"key_binder/select_first_character\": \"bracketleft\"\n");
        select_char_header.push_str("  \"key_binder/select_last_character\": \"bracketright\"\n");
    }
    let u_path = Path::new(user_dir);
    let build_schema = u_path.join("build").join(format!("{}.schema.yaml", schema_id));
    let mut base_bindings: Option<Vec<serde_yaml::Value>> = None;

    if build_schema.exists() {
        if let Ok(c) = fs::read_to_string(&build_schema) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(seq) = val
                    .get("key_binder")
                    .and_then(|kb| kb.get("bindings"))
                    .and_then(|b| b.as_sequence())
                {
                    base_bindings = Some(seq.clone());
                }
            }
        }
    }

    let is_managed_paging_binding = |item: &serde_yaml::Value| -> bool {
        let Some(map) = item.as_mapping() else { return false };
        let accept = map.get(&serde_yaml::Value::String("accept".to_string())).and_then(|v| v.as_str()).unwrap_or("");
        let send = map.get(&serde_yaml::Value::String("send".to_string())).and_then(|v| v.as_str()).unwrap_or("");
        matches!(send, "Page_Up" | "Page_Down")
            && matches!(accept, "comma" | "period" | "minus" | "equal" | "bracketleft" | "bracketright")
    };

    let format_scalar = |v: &serde_yaml::Value| -> Option<String> {
        if let Some(s) = v.as_str() {
            Some(format!("\"{}\"", yaml_escape_str(s)))
        } else if let Some(b) = v.as_bool() {
            Some(b.to_string())
        } else if let Some(i) = v.as_i64() {
            Some(i.to_string())
        } else if let Some(u) = v.as_u64() {
            Some(u.to_string())
        } else {
            None
        }
    };

    let format_binding_flow = |map: &serde_yaml::Mapping| -> String {
        let order = ["when", "accept", "send", "toggle", "select"];
        let mut parts = Vec::new();
        for key in &order {
            let yk = serde_yaml::Value::String((*key).to_string());
            if let Some(val) = map.get(&yk).and_then(format_scalar) {
                parts.push(format!("{}: {}", key, val));
            }
        }
        for (k, v) in map {
            let Some(ks) = k.as_str() else { continue };
            if order.contains(&ks) { continue; }
            if let Some(rendered) = format_scalar(v) {
                parts.push(format!("{}: {}", ks, rendered));
            }
        }
        format!("{{ {} }}", parts.join(", "))
    };

    let push_selected = |out: &mut String, seen: &mut std::collections::HashSet<String>| {
        for key in selected_keys {
            let pairs: &[(&str, &str)] = match key.as_str() {
                "comma_period" => &[("comma", "Page_Up"), ("period", "Page_Down")],
                "minus_equal" => &[("minus", "Page_Up"), ("equal", "Page_Down")],
                "bracket" => &[("bracketleft", "Page_Up"), ("bracketright", "Page_Down")],
                _ => continue,
            };
            for (accept, send) in pairs {
                let sig = format!("has_menu|{}|{}", accept, send);
                if seen.insert(sig) {
                    out.push_str(&format!("    - {{ when: has_menu, accept: {}, send: {} }}\n", accept, send));
                }
            }
        }
    };

    let push_extras = |out: &mut String, seen: &mut std::collections::HashSet<String>| {
        for (when, accept, toggle) in extra_bindings {
            let sig = format!("{}|{}|{}", when, accept, toggle);
            if seen.insert(sig) {
                out.push_str(&format!("    - {{ when: {}, accept: \"{}\", toggle: {} }}\n", when, accept, toggle));
            }
        }
    };

    if let Some(seq) = base_bindings {
        let mut seen = std::collections::HashSet::new();
        let mut lines = Vec::new();
        for item in seq {
            if is_managed_paging_binding(&item) { continue; }
            if let Some(map) = item.as_mapping() {
                let when = map.get(&serde_yaml::Value::String("when".to_string())).and_then(|v| v.as_str()).unwrap_or("");
                let accept = map.get(&serde_yaml::Value::String("accept".to_string())).and_then(|v| v.as_str()).unwrap_or("");
                let action = map
                    .get(&serde_yaml::Value::String("send".to_string()))
                    .or_else(|| map.get(&serde_yaml::Value::String("toggle".to_string())))
                    .or_else(|| map.get(&serde_yaml::Value::String("select".to_string())))
                    .and_then(|v| v.as_str().map(|s| s.to_string()).or_else(|| format_scalar(v)))
                    .unwrap_or_default();
                if action.is_empty() { continue; }
                let sig = format!("{}|{}|{}", when, accept, action);
                if seen.insert(sig) {
                    lines.push(format!("    - {}\n", format_binding_flow(map)));
                }
            }
        }

        let mut out = String::from("\n  # 翻页与按键绑定 (RimeTune 完整覆写并关闭 import_preset，彻底清除默认 -/= 等未勾选翻页键)\n");
        out.push_str(&select_char_header);
        out.push_str("  \"key_binder/import_preset\": ~\n");
        let mut extra_buf = String::new();
        push_extras(&mut extra_buf, &mut seen);
        let mut selected_buf = String::new();
        push_selected(&mut selected_buf, &mut seen);
        if lines.is_empty() && extra_buf.is_empty() && selected_buf.is_empty() {
            out.push_str("  \"key_binder/bindings\": []\n");
        } else {
            out.push_str("  \"key_binder/bindings\":\n");
            for l in lines {
                out.push_str(&l);
            }
            out.push_str(&extra_buf);
            out.push_str(&selected_buf);
        }
        return out;
    }

    if selected_keys.is_empty() && extra_bindings.is_empty() {
        return format!("\n  # 按键绑定 (选字与翻页)\n{}", select_char_header);
    }
    let mut out = String::from("\n  # 翻页与功能快捷开关按键绑定 (支持多选启用)\n");
    out.push_str(&select_char_header);
    out.push_str("  \"key_binder/bindings/+\":\n");
    let mut seen = std::collections::HashSet::new();
    push_extras(&mut out, &mut seen);
    push_selected(&mut out, &mut seen);
    out
}

pub fn build_custom_lua_yaml_block_with_options(
    scripts: &[CustomLuaScriptItem],
    translator_start_idx: usize,
    append_shi_emoji_filter: bool,
) -> String {
    let mut translators = Vec::new();
    let mut filters = Vec::new();
    let mut processors = Vec::new();
    let mut segmentors = Vec::new();

    for s in scripts {
        if !s.enabled { continue; }
        let Ok(stem) = sanitize_lua_script_name(&s.name) else { continue };
        let comp = normalize_lua_component_type(&s.component_type);
        if !s.full_path.trim().is_empty() {
            if let Ok(code) = fs::read_to_string(&s.full_path) {
                if !validate_lua_script(&code, &comp).valid {
                    continue;
                }
            }
        }
        match comp.as_str() {
            "filter" => {
                let entry = format!("lua_filter@*custom.{}", stem);
                if !filters.contains(&entry) { filters.push(entry); }
            }
            "processor" => {
                let entry = format!("lua_processor@*custom.{}", stem);
                if !processors.contains(&entry) { processors.push(entry); }
            }
            "segmentor" => {
                let entry = format!("lua_segmentor@*custom.{}", stem);
                if !segmentors.contains(&entry) { segmentors.push(entry); }
            }
            _ => {
                let entry = format!("lua_translator@*custom.{}", stem);
                if !translators.contains(&entry) { translators.push(entry); }
            }
        }
    }

    if append_shi_emoji_filter {
        let shi_filter = "lua_filter@*shi_emoji.filter".to_string();
        if !filters.contains(&shi_filter) {
            filters.push(shi_filter);
        }
    }

    if translators.is_empty() && filters.is_empty() && processors.is_empty() && segmentors.is_empty() {
        return String::new();
    }

    let mut out = String::from("\n  # 自定义 Lua 脚本与插件挂载补丁\n");
    if !processors.is_empty() {
        out.push_str("  \"engine/processors/+\":\n");
        for e in processors { out.push_str(&format!("    - {}\n", e)); }
    }
    if !segmentors.is_empty() {
        out.push_str("  \"engine/segmentors/+\":\n");
        for e in segmentors { out.push_str(&format!("    - {}\n", e)); }
    }
    if !translators.is_empty() {
        for (idx, e) in translators.iter().enumerate() {
            out.push_str(&format!("  \"engine/translators/@before {}\": {}\n", translator_start_idx + idx, e));
        }
    }
    if !filters.is_empty() {
        out.push_str("  \"engine/filters/+\":\n");
        for e in filters { out.push_str(&format!("    - {}\n", e)); }
    }
    out
}

pub fn build_shi_emoji_schema_yaml_block(cfg: &ShiEmojiConfig, active: bool) -> String {
    if !active {
        return String::new();
    }
    let tier = normalize_shi_emoji_tier(&cfg.tier);
    let skin = normalize_shi_emoji_skin(&cfg.skin);
    let gender = normalize_shi_emoji_gender(&cfg.gender);
    let default_state = normalize_shi_emoji_default_state(&cfg.default_state);
    let mut out = String::from("\n  # 诗Emoji 智能候选表情联想插件 (lua/shi_emoji/)\n");
    out.push_str("  \"engine/processors/@before 0\": lua_processor@*shi_emoji.processor\n");
    out.push_str(&format!("  \"shi_emoji/tier\": {}\n", tier));
    out.push_str(&format!("  \"shi_emoji/zero_key\": {}\n", cfg.zero_key));
    out.push_str(&format!("  \"shi_emoji/emoji_only\": {}\n", cfg.emoji_only));
    out.push_str(&format!("  \"shi_emoji/skin\": {}\n", skin));
    out.push_str(&format!("  \"shi_emoji/gender\": {}\n", gender));
    out.push_str(&format!("  \"shi_emoji/adult\": {}\n", cfg.adult));
    out.push_str("  \"switches/+\":\n");
    out.push_str("    - name: shi_emoji\n");
    if default_state == "on" {
        out.push_str("      reset: 1\n");
    } else if default_state == "off" {
        out.push_str("      reset: 0\n");
    }
    out.push_str("      states: [诗Emoji关, 诗Emoji开]\n");
    out
}

pub fn recommended_grammar_lens(model: &str, is_wanxiang_schema: bool) -> (u32, u32) {
    let is_wx_model = model.to_lowercase().contains("wanxiang");
    if is_wx_model {
        (6, if is_wanxiang_schema { 2 } else { 3 })
    } else {
        (5, 2)
    }
}

fn is_helper_schema_id(id: &str) -> bool {
    matches!(id, "radical_pinyin" | "wanxiang_reverse")
}

fn pick_preferred_schema_id(schemas: &[SchemaItem]) -> Option<String> {
    let preferred = [
        "wanxiang",
        "wanxiang_pro",
        "wanxiang_lite",
        "wanxiang_pure",
        "wanxiang_pinyin",
        "rime_ice",
        "rime_frost",
        "rime_mint",
    ];
    for pref in &preferred {
        if schemas.iter().any(|s| s.id == *pref && !is_helper_schema_id(&s.id)) {
            return Some((*pref).to_string());
        }
    }
    schemas.iter().find(|s| !is_helper_schema_id(&s.id)).map(|s| s.id.clone())
}

/// 当方案切换/卸载/快照恢复导致 default.custom.yaml 中的 schema_list 为空或指向已删除方案时，自动修复为本机实际存在的可用方案
pub fn repair_default_schema_list(user_dir: &str) -> Result<bool, String> {
    let u_path = Path::new(user_dir);
    let default_custom = u_path.join("default.custom.yaml");
    let scanned = scan_actual_installed_schemas(user_dir);
    let existing_ids: std::collections::HashSet<String> = scanned
        .iter()
        .filter(|s| !is_helper_schema_id(&s.id) && Path::new(&s.file_path).exists())
        .map(|s| s.id.clone())
        .collect();
    if existing_ids.is_empty() {
        return Ok(false);
    }

    let mut root_map = if default_custom.exists() {
        fs::read_to_string(&default_custom)
            .ok()
            .and_then(|c| serde_yaml::from_str::<serde_yaml::Mapping>(&c).ok())
            .unwrap_or_default()
    } else {
        serde_yaml::Mapping::new()
    };

    let patch_key = serde_yaml::Value::String("patch".to_string());
    let list_key = serde_yaml::Value::String("schema_list".to_string());
    let mut patch_map = root_map
        .get(&patch_key)
        .and_then(|v| v.as_mapping())
        .cloned()
        .unwrap_or_default();

    let current_ids: Vec<String> = patch_map
        .get(&list_key)
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|item| item.get("schema").and_then(|s| s.as_str()).map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    let mut valid_ids: Vec<String> = current_ids
        .iter()
        .filter(|id| existing_ids.contains(*id))
        .cloned()
        .collect();

    if valid_ids.is_empty() {
        let Some(fallback) = pick_preferred_schema_id(
            &scanned
                .iter()
                .filter(|s| existing_ids.contains(&s.id))
                .cloned()
                .collect::<Vec<_>>(),
        ) else {
            return Ok(false);
        };
        valid_ids.push(fallback);
    }

    if valid_ids == current_ids && default_custom.exists() && patch_map.contains_key(&list_key) {
        return Ok(false);
    }

    let new_seq: Vec<serde_yaml::Value> = valid_ids
        .into_iter()
        .map(|id| {
            let mut entry = serde_yaml::Mapping::new();
            entry.insert(serde_yaml::Value::String("schema".to_string()), serde_yaml::Value::String(id));
            serde_yaml::Value::Mapping(entry)
        })
        .collect();

    patch_map.insert(list_key, serde_yaml::Value::Sequence(new_seq));
    root_map.insert(patch_key, serde_yaml::Value::Mapping(patch_map));

    let out = serde_yaml::to_string(&serde_yaml::Value::Mapping(root_map))
        .map_err(|e| format!("序列化 default.custom.yaml 失败: {e}"))?;
    validate_yaml(&out, "default.custom.yaml")?;
    fs::write(&default_custom, out)
        .map_err(|e| format!("写入 default.custom.yaml 失败: {e}"))?;
    Ok(true)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UnifiedFullConfig {
    pub style: WeaselStyleConfig,
    pub preset_schemes: Vec<ColorSchemeItem>,
    pub app_options: Vec<AppOptionItem>,
    pub key_bindings: KeyBindingsConfig,
    pub fuzzy_pinyin: FuzzyPinyinConfig,
    pub rime_ice_toggles: RimeIceToggles,
    pub schemas: Vec<SchemaItem>,
    pub dict_files: Vec<DictFileInfo>,
    pub custom_dicts: Vec<CustomDictItem>,
    #[serde(default)]
    pub custom_punct_rules: Vec<CustomPunctRule>,
    #[serde(default)]
    pub custom_lua_scripts: Vec<CustomLuaScriptItem>,
    #[serde(default)]
    pub shi_emoji: ShiEmojiConfig,
    #[serde(default)]
    pub shi_emoji_installed: bool,
}

pub fn parse_weasel_color(val: &serde_yaml::Value, color_format: &str) -> Option<String> {
    let int_val: u64 = match val {
        serde_yaml::Value::Number(n) => n.as_u64()?,
        serde_yaml::Value::String(s) => {
            let s_trim = s.trim();
            if s_trim.starts_with('#') {
                return Some(s_trim.to_string());
            }
            let clean = s_trim.trim_start_matches("0x").trim_start_matches("0X");
            u64::from_str_radix(clean, 16).ok()?
        }
        _ => return None,
    };

    let fmt = color_format.trim().to_ascii_lowercase();
    if fmt == "rgba" {
        // 0xRRGGBB (或 0xRRGGBBAA)
        let (r, g, b) = if int_val > 0xFFFFFF {
            (((int_val >> 24) & 0xFF) as u8, ((int_val >> 16) & 0xFF) as u8, ((int_val >> 8) & 0xFF) as u8)
        } else {
            (((int_val >> 16) & 0xFF) as u8, ((int_val >> 8) & 0xFF) as u8, (int_val & 0xFF) as u8)
        };
        Some(format!("#{:02X}{:02X}{:02X}", r, g, b))
    } else if fmt == "argb" {
        // 0xAARRGGBB: 低 24 位为 RRGGBB
        let r = ((int_val >> 16) & 0xFF) as u8;
        let g = ((int_val >> 8) & 0xFF) as u8;
        let b = (int_val & 0xFF) as u8;
        Some(format!("#{:02X}{:02X}{:02X}", r, g, b))
    } else {
        // 默认 Weasel 经典格式: ABGR / BGR (0x00BBGGRR 或 0xAABBGGRR)
        // 0-7 位: RED
        // 8-15 位: GREEN
        // 16-23 位: BLUE
        let r = (int_val & 0xFF) as u8;
        let g = ((int_val >> 8) & 0xFF) as u8;
        let b = ((int_val >> 16) & 0xFF) as u8;
        Some(format!("#{:02X}{:02X}{:02X}", r, g, b))
    }
}

fn hex_color_normalize(val: &serde_yaml::Value) -> String {
    parse_weasel_color(val, "abgr").unwrap_or_else(|| {
        match val {
            serde_yaml::Value::String(s) => {
                let s_trim = s.trim();
                if s_trim.starts_with('#') {
                    s_trim.to_string()
                } else {
                    format!("#{}", s_trim.trim_start_matches("0x").trim_start_matches("0X"))
                }
            }
            _ => "#000000".to_string(),
        }
    })
}

pub fn to_weasel_hex_formatted(color_str: &str, color_format: Option<&str>) -> String {
    let clean = color_str.trim().trim_start_matches('#').trim_start_matches("0x").trim_start_matches("0X");
    if clean.is_empty() {
        return "0x000000".to_string();
    }
    let fmt = color_format.unwrap_or("abgr").trim().to_ascii_lowercase();
    if fmt == "rgba" {
        format!("0x{:0>6}", clean.to_lowercase())
    } else if fmt == "argb" {
        if clean.len() <= 6 {
            format!("0xff{:0>6}", clean.to_lowercase())
        } else {
            format!("0x{:0>8}", clean.to_lowercase())
        }
    } else {
        // Weasel 默认标准颜色格式 ABGR/BGR: 0xBBGGRR
        if let Ok(val) = u32::from_str_radix(clean, 16) {
            let r = (val >> 16) & 0xFF;
            let g = (val >> 8) & 0xFF;
            let b = val & 0xFF;
            let bgr = (b << 16) | (g << 8) | r;
            format!("0x{:06x}", bgr)
        } else {
            format!("0x{:0>6}", clean.to_lowercase())
        }
    }
}

pub fn to_weasel_hex(color_str: &str) -> String {
    to_weasel_hex_formatted(color_str, Some("abgr"))
}

pub fn dedent_yaml(input: &str) -> String {
    let lines: Vec<&str> = input.lines().collect();
    let mut start = 0;
    while start < lines.len() && lines[start].trim().is_empty() {
        start += 1;
    }
    let mut end = lines.len();
    while end > start && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    if start >= end {
        return String::new();
    }
    let active_lines = &lines[start..end];

    let mut min_indent = usize::MAX;
    for line in active_lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
        if indent < min_indent {
            min_indent = indent;
        }
    }
    if min_indent == usize::MAX || min_indent == 0 {
        return active_lines.join("\n");
    }
    let mut result = String::new();
    for line in active_lines {
        if line.len() >= min_indent {
            result.push_str(&line[min_indent..]);
        } else {
            result.push_str(line.trim_start());
        }
        result.push('\n');
    }
    result
}

pub fn slugify_scheme_id(name: &str) -> String {
    let candidate_str = if let Some((_, right)) = name.split_once('/') {
        right
    } else if let Some((_, right)) = name.split_once('／') {
        right
    } else {
        name
    };

    let mut id = String::new();
    for ch in candidate_str.chars() {
        if ch.is_ascii_alphanumeric() {
            id.push(ch.to_ascii_lowercase());
        } else if ch == ' ' || ch == '-' || ch == '_' {
            if !id.ends_with('_') && !id.is_empty() {
                id.push('_');
            }
        }
    }
    let id = id.trim_matches('_').to_string();
    if !id.is_empty() {
        id
    } else {
        let now_sec = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        format!("custom_{}", now_sec)
    }
}

pub fn parse_color_scheme_yaml(yaml_str: &str) -> Result<ColorSchemeItem, String> {
    let dedented = dedent_yaml(yaml_str);
    if dedented.trim().is_empty() {
        return Err("YAML 内容不能为空".to_string());
    }

    let val: serde_yaml::Value = serde_yaml::from_str(&dedented)
        .map_err(|e| format!("YAML 格式解析失败: {}", e))?;

    let root_map = val.as_mapping().ok_or_else(|| "YAML 根结构必须是键值对映射".to_string())?;

    let mut detected_id: Option<String> = None;
    let mut scheme_map: Option<serde_yaml::Mapping> = None;

    if let Some(pcs) = root_map.get(&serde_yaml::Value::String("preset_color_schemes".to_string())).and_then(|v| v.as_mapping()) {
        if let Some((first_k, first_v)) = pcs.iter().next() {
            if let Some(sid) = first_k.as_str() {
                detected_id = Some(sid.to_string());
            }
            if let Some(sub_m) = first_v.as_mapping() {
                scheme_map = Some(sub_m.clone());
            }
        }
    } else if root_map.len() == 1 {
        let (k, v) = root_map.iter().next().unwrap();
        if let (Some(k_str), Some(sub_m)) = (k.as_str(), v.as_mapping()) {
            if !k_str.contains('/') {
                detected_id = Some(k_str.to_string());
                scheme_map = Some(sub_m.clone());
            }
        }
    }

    let direct_map = if scheme_map.is_none() {
        let has_slash_keys = root_map.keys().any(|k| k.as_str().map_or(false, |s| s.contains('/')));
        if has_slash_keys {
            let mut reconstructed = serde_yaml::Mapping::new();
            for (k, v) in root_map {
                if let Some(k_str) = k.as_str() {
                    let field = if let Some(pos) = k_str.rfind('/') {
                        let parts: Vec<&str> = k_str.split('/').collect();
                        if parts.len() >= 2 && detected_id.is_none() {
                            detected_id = Some(parts[1].to_string());
                        }
                        &k_str[pos + 1..]
                    } else {
                        k_str
                    };
                    reconstructed.insert(serde_yaml::Value::String(field.to_string()), v.clone());
                }
            }
            Some(reconstructed)
        } else {
            None
        }
    } else {
        None
    };

    let target_map = direct_map.or(scheme_map).unwrap_or_else(|| root_map.clone());

    let get_str = |key: &str| -> Option<String> {
        target_map.get(&serde_yaml::Value::String(key.to_string()))
            .and_then(|v| match v {
                serde_yaml::Value::String(s) => Some(s.clone()),
                serde_yaml::Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
    };

    let name = get_str("name").unwrap_or_else(|| "自定义皮肤".to_string());
    let author = get_str("author").unwrap_or_else(|| "User".to_string());
    let color_format = get_str("color_format").or_else(|| Some("argb".to_string()));
    let fmt_str = color_format.as_deref().unwrap_or("argb");

    let id = detected_id.unwrap_or_else(|| slugify_scheme_id(&name));

    let extract_color = |key: &str, default_val: &str| -> String {
        if let Some(val) = target_map.get(&serde_yaml::Value::String(key.to_string())) {
            parse_weasel_color(val, fmt_str).unwrap_or_else(|| default_val.to_string())
        } else {
            default_val.to_string()
        }
    };

    let extract_opt_color = |key: &str| -> Option<String> {
        target_map.get(&serde_yaml::Value::String(key.to_string()))
            .and_then(|val| parse_weasel_color(val, fmt_str))
    };

    // 默认黑白配色填充策略（没有指定的颜色默认黑或白）
    let back_color = extract_color("back_color", "#FFFFFF");
    let text_color = extract_color("text_color", "#000000");
    let label_color = extract_color("label_color", "#888888");
    let candidate_text_color = extract_color("candidate_text_color", &text_color);
    let hilited_text_color = extract_color("hilited_text_color", "#FFFFFF");
    let hilited_back_color = extract_color("hilited_back_color", "#3498DB");

    let hilited_candidate_back_color = extract_opt_color("hilited_candidate_back_color")
        .or_else(|| Some(hilited_back_color.clone()));
    let hilited_candidate_text_color = extract_opt_color("hilited_candidate_text_color")
        .or_else(|| Some(hilited_text_color.clone()));
    let hilited_comment_text_color = extract_opt_color("hilited_comment_text_color");

    let hilited_mark_color = extract_opt_color("hilited_mark_color");
    let shadow_color = extract_opt_color("shadow_color");

    let border_color = extract_color("border_color", "#E2E8F0");
    let comment_text_color = extract_color("comment_text_color", "#888888");

    Ok(ColorSchemeItem {
        id,
        name,
        author,
        color_format,
        back_color,
        text_color,
        label_color,
        candidate_text_color,
        hilited_text_color,
        hilited_back_color,
        hilited_candidate_text_color,
        hilited_candidate_back_color,
        hilited_comment_text_color,
        hilited_mark_color,
        shadow_color,
        border_color,
        comment_text_color,
    })
}

pub fn is_scheme_modified(curr: &ColorSchemeItem, defaults: &[ColorSchemeItem]) -> bool {
    if let Some(def) = defaults.iter().find(|s| s.id == curr.id) {
        let eq = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
        let opt_eq = |a: &Option<String>, b: &Option<String>| match (a, b) {
            (None, None) => true,
            (Some(x), Some(y)) => eq(x, y),
            _ => false,
        };

        !(eq(&curr.back_color, &def.back_color)
            && eq(&curr.text_color, &def.text_color)
            && eq(&curr.label_color, &def.label_color)
            && eq(&curr.candidate_text_color, &def.candidate_text_color)
            && eq(&curr.hilited_text_color, &def.hilited_text_color)
            && eq(&curr.hilited_back_color, &def.hilited_back_color)
            && opt_eq(&curr.hilited_candidate_back_color, &def.hilited_candidate_back_color)
            && opt_eq(&curr.hilited_candidate_text_color, &def.hilited_candidate_text_color)
            && opt_eq(&curr.hilited_comment_text_color, &def.hilited_comment_text_color)
            && opt_eq(&curr.hilited_mark_color, &def.hilited_mark_color)
            && opt_eq(&curr.shadow_color, &def.shadow_color)
            && eq(&curr.border_color, &def.border_color)
            && eq(&curr.comment_text_color, &def.comment_text_color))
    } else {
        true
    }
}

pub fn get_builtin_schemes() -> Vec<ColorSchemeItem> {
    vec![
        ColorSchemeItem {
            id: "win11light".to_string(),
            name: "Win11 浅色 / Win11light".to_string(),
            author: "Microsoft / User".to_string(),
            color_format: Some("argb".to_string()),
            back_color: "#F9F9F9".to_string(),
            text_color: "#191919".to_string(),
            label_color: "#191919".to_string(),
            candidate_text_color: "#191919".to_string(),
            hilited_text_color: "#191919".to_string(),
            hilited_back_color: "#F0F0F0".to_string(),
            hilited_candidate_text_color: Some("#191919".to_string()),
            hilited_candidate_back_color: Some("#F0F0F0".to_string()),
            hilited_comment_text_color: None,
            hilited_mark_color: Some("#0067C0".to_string()),
            shadow_color: Some("#00000020".to_string()),
            border_color: "#00000000".to_string(),
            comment_text_color: "#888888".to_string(),
        },
        ColorSchemeItem {
            id: "win11dark".to_string(),
            name: "Win11 暗色 / Win11Dark".to_string(),
            author: "Microsoft / User".to_string(),
            color_format: Some("argb".to_string()),
            back_color: "#2C2C2C".to_string(),
            text_color: "#F9F9F9".to_string(),
            label_color: "#F9F9F9".to_string(),
            candidate_text_color: "#F9F9F9".to_string(),
            hilited_text_color: "#F9F9F9".to_string(),
            hilited_back_color: "#383838".to_string(),
            hilited_candidate_text_color: Some("#F9F9F9".to_string()),
            hilited_candidate_back_color: Some("#383838".to_string()),
            hilited_comment_text_color: None,
            hilited_mark_color: Some("#4CC2FF".to_string()),
            shadow_color: Some("#00000020".to_string()),
            border_color: "#00000000".to_string(),
            comment_text_color: "#888888".to_string(),
        },
        ColorSchemeItem {
            id: "nord".to_string(),
            name: "远山雪 · Nord (推荐)".to_string(),
            author: "Mirtle".to_string(),
            color_format: Some("rgba".to_string()),
            back_color: "#ECEFF4".to_string(),
            text_color: "#2E3440".to_string(),
            label_color: "#4C566A".to_string(),
            candidate_text_color: "#2E3440".to_string(),
            hilited_text_color: "#ECEFF4".to_string(),
            hilited_back_color: "#88C0D0".to_string(),
            hilited_candidate_text_color: Some("#2E3440".to_string()),
            hilited_candidate_back_color: Some("#8FBCBB".to_string()),
            hilited_comment_text_color: Some("#BF616A".to_string()),
            hilited_mark_color: None,
            shadow_color: None,
            border_color: "#D8DEE9".to_string(),
            comment_text_color: "#D08770".to_string(),
        },
        ColorSchemeItem {
            id: "cool_breeze".to_string(),
            name: "清风 · Cool Breeze".to_string(),
            author: "skoj".to_string(),
            color_format: Some("abgr".to_string()),
            back_color: "#FBFBFF".to_string(),
            text_color: "#FF0000".to_string(),
            label_color: "#4C566A".to_string(),
            candidate_text_color: "#009100".to_string(),
            hilited_text_color: "#CE0000".to_string(),
            hilited_back_color: "#FBFBFF".to_string(),
            hilited_candidate_text_color: Some("#3A006F".to_string()),
            hilited_candidate_back_color: Some("#ACD6FF".to_string()),
            hilited_comment_text_color: Some("#009100".to_string()),
            hilited_mark_color: None,
            shadow_color: None,
            border_color: "#AAAAFF".to_string(),
            comment_text_color: "#000000".to_string(),
        },
        ColorSchemeItem {
            id: "purity_of_form".to_string(),
            name: "纯粹 · Purity 白".to_string(),
            author: "rime-ice".to_string(),
            color_format: Some("rgba".to_string()),
            back_color: "#FFFFFF".to_string(),
            text_color: "#2C3E50".to_string(),
            label_color: "#7F8C8D".to_string(),
            candidate_text_color: "#2C3E50".to_string(),
            hilited_text_color: "#FFFFFF".to_string(),
            hilited_back_color: "#3498DB".to_string(),
            hilited_candidate_text_color: Some("#FFFFFF".to_string()),
            hilited_candidate_back_color: Some("#3498DB".to_string()),
            hilited_comment_text_color: None,
            hilited_mark_color: None,
            shadow_color: None,
            border_color: "#E2E8F0".to_string(),
            comment_text_color: "#95A5A6".to_string(),
        },
        ColorSchemeItem {
            id: "wechat".to_string(),
            name: "微信键盘风格".to_string(),
            author: "WeaselTune".to_string(),
            color_format: Some("rgba".to_string()),
            back_color: "#F7F7F7".to_string(),
            text_color: "#181818".to_string(),
            label_color: "#888888".to_string(),
            candidate_text_color: "#181818".to_string(),
            hilited_text_color: "#FFFFFF".to_string(),
            hilited_back_color: "#07C160".to_string(),
            hilited_candidate_text_color: Some("#FFFFFF".to_string()),
            hilited_candidate_back_color: Some("#07C160".to_string()),
            hilited_comment_text_color: None,
            hilited_mark_color: None,
            shadow_color: None,
            border_color: "#E5E5E5".to_string(),
            comment_text_color: "#7F7F7F".to_string(),
        },
        ColorSchemeItem {
            id: "dark_temple".to_string(),
            name: "暗黑禅境 · Dark".to_string(),
            author: "Chao".to_string(),
            color_format: Some("rgba".to_string()),
            back_color: "#1E222A".to_string(),
            text_color: "#ABB2BF".to_string(),
            label_color: "#5C6370".to_string(),
            candidate_text_color: "#ABB2BF".to_string(),
            hilited_text_color: "#FFFFFF".to_string(),
            hilited_back_color: "#61AFEF".to_string(),
            hilited_candidate_text_color: Some("#FFFFFF".to_string()),
            hilited_candidate_back_color: Some("#61AFEF".to_string()),
            hilited_comment_text_color: None,
            hilited_mark_color: None,
            shadow_color: None,
            border_color: "#282C34".to_string(),
            comment_text_color: "#E5C07B".to_string(),
        },
        ColorSchemeItem {
            id: "solarized_dark".to_string(),
            name: "日光暗 · Solarized".to_string(),
            author: "Ethan".to_string(),
            color_format: Some("rgba".to_string()),
            back_color: "#002B36".to_string(),
            text_color: "#839496".to_string(),
            label_color: "#586E75".to_string(),
            candidate_text_color: "#93A1A1".to_string(),
            hilited_text_color: "#FDF6E3".to_string(),
            hilited_back_color: "#268BD2".to_string(),
            hilited_candidate_text_color: Some("#FDF6E3".to_string()),
            hilited_candidate_back_color: Some("#268BD2".to_string()),
            hilited_comment_text_color: None,
            hilited_mark_color: None,
            shadow_color: None,
            border_color: "#073642".to_string(),
            comment_text_color: "#B58900".to_string(),
        },
    ]
}

pub fn load_preset_color_schemes(user_dir: &str) -> Vec<ColorSchemeItem> {
    let mut list = Vec::new();
    let mut candidates = vec![
        PathBuf::from(user_dir).join("weasel.yaml"),
        PathBuf::from(user_dir).join("squirrel.yaml"),
    ];

    let (detected_root, _, _) = crate::detector::detect_weasel_paths();
    if let Some(wr) = detected_root {
        candidates.push(Path::new(&wr).join("data").join("weasel.yaml"));
    }
    #[cfg(target_os = "linux")]
    {
        for dir in &["/usr/share/rime-data", "/usr/local/share/rime-data", "/usr/share/rime"] {
            candidates.push(PathBuf::from(dir).join("weasel.yaml"));
            candidates.push(PathBuf::from(dir).join("squirrel.yaml"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from("/Library/Input Methods/Squirrel.app/Contents/SharedSupport/squirrel.yaml"));
    }
    #[cfg(windows)]
    {
        for fallback in &[
            r"C:\Program Files\Rime\weasel-0.17.0\data\weasel.yaml",
            r"C:\Program Files\Rime\weasel\data\weasel.yaml",
        ] {
            candidates.push(PathBuf::from(fallback));
        }
    }

    for path in &candidates {
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                    if let Some(schemes) = val.get("preset_color_schemes").and_then(|v| v.as_mapping()) {
                        for (k, v) in schemes {
                            let id = k.as_str().unwrap_or_default().to_string();
                            let name = v.get("name").and_then(|n| n.as_str()).unwrap_or(&id).to_string();
                            let author = v.get("author").and_then(|a| a.as_str()).unwrap_or("Rime").to_string();
                            let fmt = v.get("color_format").and_then(|f| f.as_str()).unwrap_or("abgr");

                            let back = parse_weasel_color(v.get("back_color").unwrap_or(&serde_yaml::Value::Null), fmt)
                                .unwrap_or_else(|| "#ECEFF4".to_string());
                            let text = parse_weasel_color(v.get("text_color").unwrap_or(&serde_yaml::Value::Null), fmt)
                                .unwrap_or_else(|| "#2E3440".to_string());
                            let label = parse_weasel_color(v.get("label_color").unwrap_or(&serde_yaml::Value::Null), fmt)
                                .unwrap_or_else(|| text.clone());
                            let candidate = parse_weasel_color(v.get("candidate_text_color").unwrap_or(&serde_yaml::Value::Null), fmt)
                                .unwrap_or_else(|| text.clone());
                            let hilited_text = parse_weasel_color(v.get("hilited_text_color").unwrap_or(&serde_yaml::Value::Null), fmt)
                                .unwrap_or_else(|| text.clone());
                            let hilited_back = parse_weasel_color(v.get("hilited_back_color").unwrap_or(&serde_yaml::Value::Null), fmt)
                                .unwrap_or_else(|| back.clone());
                            let hilited_candidate_text = v.get("hilited_candidate_text_color").and_then(|c| parse_weasel_color(c, fmt));
                            let hilited_candidate_back = v.get("hilited_candidate_back_color").and_then(|c| parse_weasel_color(c, fmt));
                            let hilited_comment = v.get("hilited_comment_text_color")
                                .and_then(|c| parse_weasel_color(c, fmt))
                                .or_else(|| {
                                    if id == "cool_breeze" {
                                        Some(candidate.clone())
                                    } else {
                                        None
                                    }
                                });
                            let hilited_mark = v.get("hilited_mark_color").and_then(|c| parse_weasel_color(c, fmt));
                            let shadow = v.get("shadow_color").and_then(|c| parse_weasel_color(c, fmt));
                            let border = parse_weasel_color(v.get("border_color").unwrap_or(&serde_yaml::Value::Null), fmt)
                                .unwrap_or_else(|| back.clone());
                            let comment = parse_weasel_color(v.get("comment_text_color").unwrap_or(&serde_yaml::Value::Null), fmt)
                                .unwrap_or_else(|| {
                                    if id == "cool_breeze" {
                                        "#000000".to_string()
                                    } else {
                                        label.clone()
                                    }
                                });

                            list.push(ColorSchemeItem {
                                id,
                                name,
                                author,
                                color_format: Some(fmt.to_string()),
                                back_color: back,
                                text_color: text,
                                label_color: label,
                                candidate_text_color: candidate,
                                hilited_text_color: hilited_text,
                                hilited_back_color: hilited_back,
                                hilited_candidate_text_color: hilited_candidate_text,
                                hilited_candidate_back_color: hilited_candidate_back,
                                hilited_comment_text_color: hilited_comment,
                                hilited_mark_color: hilited_mark,
                                shadow_color: shadow,
                                border_color: border,
                                comment_text_color: comment,
                            });
                        }
                    }
                }
            }
            if !list.is_empty() {
                break;
            }
        }
    }

    if list.is_empty() {
        list = get_builtin_schemes();
    }

    list
}

pub fn scan_actual_installed_schemas(user_dir: &str) -> Vec<SchemaItem> {
    let mut schemas = Vec::new();
    let u_path = Path::new(user_dir);

    // 确定所有需要扫描方案的目录（严格仅扫描用户配置根目录与系统预置共享 data 根目录，绝对不扫描 build/backup/sync 等子目录）
    let (detected_root, _, _) = crate::detector::detect_weasel_paths();
    let mut scan_dirs = vec![u_path.to_path_buf()];
    if let Some(wr) = detected_root {
        let p = Path::new(&wr).join("data");
        if p.exists() && !scan_dirs.contains(&p) {
            scan_dirs.push(p);
        }
    }
    #[cfg(target_os = "linux")]
    {
        for dir in &["/usr/share/rime-data", "/usr/local/share/rime-data", "/usr/share/rime"] {
            let p = PathBuf::from(dir);
            if p.exists() && !scan_dirs.contains(&p) {
                scan_dirs.push(p);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let p = PathBuf::from("/Library/Input Methods/Squirrel.app/Contents/SharedSupport");
        if p.exists() && !scan_dirs.contains(&p) {
            scan_dirs.push(p);
        }
    }
    #[cfg(windows)]
    {
        for fallback in &[
            r"C:\Program Files\Rime\weasel-0.17.0\data",
            r"C:\Program Files\Rime\weasel\data",
            r"C:\Program Files (x86)\Rime\weasel\data",
        ] {
            let fb_path = PathBuf::from(fallback);
            if fb_path.exists() && !scan_dirs.contains(&fb_path) {
                scan_dirs.push(fb_path);
            }
        }
    }

    // 0. 读取 user.yaml 中的 previously_selected_schema 作为最高优先级激活首选方案
    let mut previously_selected = None;
    let user_yaml = u_path.join("user.yaml");
    if user_yaml.exists() {
        if let Ok(c) = fs::read_to_string(&user_yaml) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(prev) = val.get("var").and_then(|v| v.get("previously_selected_schema")).and_then(|s| s.as_str()) {
                    let trimmed = prev.trim();
                    if !trimmed.is_empty() {
                        previously_selected = Some(trimmed.to_string());
                    }
                }
            }
        }
    }

    // 读取 default.custom.yaml 获取当前生效的方案列表
    let mut active_ids = Vec::new();
    let default_custom = u_path.join("default.custom.yaml");
    if default_custom.exists() {
        if let Ok(c) = fs::read_to_string(&default_custom) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(list) = val.get("patch").and_then(|p| p.get("schema_list")).and_then(|l| l.as_sequence()) {
                    let ids: Vec<String> = list.iter()
                        .filter_map(|item| item.get("schema").and_then(|s| s.as_str()).map(|s| s.to_string()))
                        .collect();
                    if !ids.is_empty() {
                        active_ids = ids;
                    }
                }
            }
        }
    }
    // 若 custom 中未配置，尝试读取 default.yaml 中的 schema_list
    if active_ids.is_empty() {
        let default_yaml = u_path.join("default.yaml");
        if default_yaml.exists() {
            if let Ok(c) = fs::read_to_string(&default_yaml) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                    if let Some(list) = val.get("schema_list").and_then(|l| l.as_sequence()) {
                        let ids: Vec<String> = list.iter()
                            .filter_map(|item| item.get("schema").and_then(|s| s.as_str()).map(|s| s.to_string()))
                            .collect();
                        if !ids.is_empty() {
                            active_ids = ids;
                        }
                    }
                }
            }
        }
    }
    // 若依然为空，尝试从 build/default.yaml 中读取（Rime 构建产物中的 schema_list 反映部署后的激活状态）
    if active_ids.is_empty() {
        let build_default = u_path.join("build").join("default.yaml");
        if build_default.exists() {
            if let Ok(c) = fs::read_to_string(&build_default) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                    if let Some(list) = val.get("schema_list").and_then(|l| l.as_sequence()) {
                        let ids: Vec<String> = list.iter()
                            .filter_map(|item| item.get("schema").and_then(|s| s.as_str()).map(|s| s.to_string()))
                            .collect();
                        if !ids.is_empty() {
                            active_ids = ids;
                        }
                    }
                }
            }
        }
    }

    // 若 user.yaml 指定了当前运行态真实激活的方案，且其处于当前有效方案列表中，将其置顶于 active_ids 的首位
    if let Some(prev) = previously_selected {
        if let Some(pos) = active_ids.iter().position(|id| id == &prev) {
            active_ids.remove(pos);
            active_ids.insert(0, prev);
        } else if active_ids.is_empty() {
            let exists = scan_dirs.iter().any(|d| d.join(format!("{}.schema.yaml", prev)).exists());
            if exists {
                active_ids.push(prev);
            }
        }
    }

    if active_ids.is_empty() {
        // 单个主力方案保底：优先检测用户目录下实际存在的方案文件
        for candidate in &["rime_frost", "rime_mint", "wanxiang", "rime_ice", "luna_pinyin"] {
            if u_path.join(format!("{}.schema.yaml", candidate)).exists() {
                active_ids.push(candidate.to_string());
                break;
            }
        }
        if active_ids.is_empty() {
            // 扫描用户目录及系统共享目录中存在的第一个真实方案
            for dir in &scan_dirs {
                if let Ok(entries) = fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if let Some(fname) = path.file_name().and_then(|f| f.to_str()) {
                            if fname.ends_with(".schema.yaml") {
                                let id = fname.replace(".schema.yaml", "");
                                if id != "radical_pinyin" && id != "wanxiang_reverse" {
                                    active_ids.push(id);
                                    break;
                                }
                            }
                        }
                    }
                }
                if !active_ids.is_empty() {
                    break;
                }
            }
        }
        if active_ids.is_empty() {
            active_ids.push("luna_pinyin".to_string());
        }
    }

    // 现代流行开源输入方案（白霜、薄荷、万象、雾凇等）与经典官方方案映射表
    let known_schema_names: std::collections::HashMap<&str, (&str, &str)> = [
        ("rime_frost", ("白霜拼音", "基于高质量现代语料与分词权重的拼音方案")),
        ("rime_frost_double_pinyin", ("白霜·自然码双拼", "白霜拼音自然码双拼方案")),
        ("rime_frost_double_pinyin_flypy", ("白霜·小鹤双拼", "白霜拼音小鹤双拼方案")),
        ("rime_frost_double_pinyin_mspy", ("白霜·微软双拼", "白霜拼音微软双拼方案")),
        ("rime_frost_double_pinyin_sogou", ("白霜·搜狗双拼", "白霜拼音搜狗双拼方案")),
        ("rime_frost_double_pinyin_ziguang", ("白霜·紫光双拼", "白霜拼音紫光双拼方案")),
        ("rime_frost_double_pinyin_abc", ("白霜·智能ABC双拼", "白霜拼音智能ABC双拼方案")),
        ("rime_frost_wubi86", ("白霜·五笔86", "白霜拼音五笔86形码方案")),
        ("rime_frost_moqi_single_xh", ("白霜·墨奇音形", "白霜墨奇音形鹤拼方案")),
        ("rime_frost_t9", ("白霜·九键拼音", "白霜拼音九键拼音方案")),
        ("rime_mint", ("薄荷拼音", "薄荷全拼输入方案，集成丰富辅助功能")),
        ("rime_mint_flypy", ("薄荷·小鹤双拼", "薄荷拼音小鹤混输方案")),
        ("wanxiang", ("万象拼音", "万象多模中文输入方案，支持带调词库与超级提示")),
        ("wanxiang_t9", ("万象·九键拼音", "万象拼音九键拼音方案")),
        ("wanxiang_t9i", ("万象·九键拼音i", "万象九键带声调方案")),
        ("wanxiang_english", ("万象·英文输入", "万象拼音专属英文输入模块")),
        ("wanxiang_phrase", ("万象·用户词库", "万象自定义短语与词库")),
        ("wanxiang_reverse", ("万象·反查辅码", "万象部件拆字与反查辅码")),
        ("rime_ice", ("雾凇拼音", "现代汉语拼音方案，内置精准词库")),
        ("luna_pinyin", ("朙月拼音", "小狼毫官方经典繁体全拼输入方案")),
        ("luna_pinyin_simp", ("朙月拼音·简化字", "官方经典中文拼音输入方案（规范简体字）")),
        ("luna_pinyin_fluency", ("朙月拼音·語句流", "整句连打优先的拼音输入方案")),
        ("luna_pinyin_tw", ("朙月拼音·臺灣正體", "臺灣正體字常用拼音方案")),
        ("terra_pinyin", ("地球拼音", "包含声调标注的汉语拼音输入方案")),
        ("bopomofo", ("注音", "臺灣常用注音符號鍵盤配置")),
        ("bopomofo_tw", ("注音·臺灣正體", "臺灣正體字注音輸入方案")),
        ("cangjie5", ("倉頡五代", "經典中文形碼輸入方案第五代")),
        ("stroke", ("五筆畫", "橫豎撇捺折五筆劃輸入方案")),
        ("wubi86", ("五筆字型86版", "王碼五筆經典形碼方案")),
        ("wubi98_mint", ("五笔98·薄荷", "薄荷定制98五笔方案")),
        ("wubi86_jidian", ("极点五笔86", "极点五笔86字型输入方案")),
        ("wubi_pinyin", ("五筆·拼音", "五筆與拼音混合混輸方案")),
        ("double_pinyin", ("自然碼雙拼", "經典自然碼雙拼映射方案")),
        ("double_pinyin_mspy", ("微軟雙拼", "Windows 經典微軟雙拼方案")),
        ("double_pinyin_flypy", ("小鶴雙拼", "小鶴雙拼音節輸入方案")),
    ].into_iter().collect();

    for dir in scan_dirs {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(fname) = path.file_name().and_then(|f| f.to_str()) {
                        if fname.ends_with(".schema.yaml") {
                            let id = fname.replace(".schema.yaml", "");
                            // 排除内部反查辅码组件（如 radical_pinyin 部件拆字、wanxiang_reverse 反查辅码）
                            // 它们仅供拼音方案内嵌反查调用，绝非独立可切换的输入法方案，不应出现在方案选单与方案区中
                            if id == "radical_pinyin" || id == "wanxiang_reverse" {
                                continue;
                            }

                            // 用户目录优先，若已存在相同方案 ID 则跳过共享库版本
                            if schemas.iter().any(|s: &SchemaItem| s.id == id) {
                                continue;
                            }

                            let mut name = id.clone();
                            let mut desc = "本地输入方案".to_string();

                            if let Some(&(k_name, k_desc)) = known_schema_names.get(id.as_str()) {
                                name = k_name.to_string();
                                desc = k_desc.to_string();
                            }

                            // 尝试读取 schema 文件头精准解析 name / description
                            if let Ok(content) = fs::read_to_string(&path) {
                                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                                    if let Some(schema_meta) = val.get("schema") {
                                        if let Some(n) = schema_meta.get("name").and_then(|v| v.as_str()) {
                                            name = n.to_string();
                                        }
                                        if let Some(d) = schema_meta.get("description").and_then(|v| v.as_str()) {
                                            desc = d.lines().next().unwrap_or(&desc).to_string();
                                        }
                                    }
                                }
                            }

                            let enabled = active_ids.contains(&id);
                            schemas.push(SchemaItem {
                                id,
                                name,
                                enabled,
                                description: desc,
                                file_path: path.to_string_lossy().to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // 若扫描为空，以官方经典方案朙月拼音保底
    if schemas.is_empty() {
        schemas.push(SchemaItem {
            id: "luna_pinyin".to_string(),
            name: "朙月拼音".to_string(),
            enabled: true,
            description: "Rime 官方经典全拼输入方案".to_string(),
            file_path: u_path.join("luna_pinyin.schema.yaml").to_string_lossy().to_string(),
        });
    }

    // 默认排序：已激活的按照 active_ids 中的顺序排在最前面；未激活的按照名称排序排在后面
    schemas.sort_by(|a, b| {
        match (a.enabled, b.enabled) {
            (true, true) => {
                let pos_a = active_ids.iter().position(|id| id == &a.id).unwrap_or(usize::MAX);
                let pos_b = active_ids.iter().position(|id| id == &b.id).unwrap_or(usize::MAX);
                pos_a.cmp(&pos_b)
            }
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => a.name.cmp(&b.name),
        }
    });
    schemas
}

/// 扫描并枚举系统已安装的 TrueType/OpenType 字体
pub fn enumerate_system_fonts() -> Vec<String> {
    use std::collections::BTreeSet;

    let mut fonts = BTreeSet::new();

    // 跨平台高频优质中文与英文无衬线/等宽字体保底
    let curated = [
        "Microsoft YaHei UI",
        "Microsoft YaHei",
        "Segoe UI",
        "HarmonyOS Sans SC",
        "LXGW WenKai",
        "霞鹜文楷",
        "PingFang SC",
        "Hiragino Sans GB",
        "DengXian",
        "Source Han Sans CN",
        "思源黑体",
        "Noto Sans CJK SC",
        "Noto Sans SC",
        "WenQuanYi Micro Hei",
        "DejaVu Sans",
        "Noto Sans Mono",
        "Fira Code",
        "JetBrains Mono",
        "Cascadia Code",
        "Consolas",
        "SimSun",
        "KaiTi",
        "FangSong",
    ];

    for f in &curated {
        fonts.insert(f.to_string());
    }

    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;

        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(font_key) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Fonts") {
            for (name, _) in font_key.enum_values().flatten() {
                let mut clean = name.clone();
                if let Some(idx) = clean.find('(') {
                    clean = clean[..idx].trim().to_string();
                }
                for part in clean.split('&') {
                    let p = part.trim();
                    if !p.is_empty() && !p.starts_with('@') && p.len() > 1 {
                        fonts.insert(p.to_string());
                    }
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        // 1. 调用系统 fontconfig 命令 `fc-list : family`
        if let Ok(output) = std::process::Command::new("fc-list").arg(":").arg("family").output() {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                for line in text.lines() {
                    for family in line.split(',') {
                        let name = family.trim();
                        if !name.is_empty() && !name.starts_with('@') && name.len() > 1 {
                            fonts.insert(name.to_string());
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        // 1. 优先通过 macOS 原生 AppKit NSFontManager 获取精确的 CoreText/NSFont 字体族名
        //    （自动包含系统字体、下载的中文字体 Songti SC/Kaiti SC/Yuanti SC 及 ~/Library/Fonts 用户字体，与鼠须管底层解析 100% 一致）
        let mut loaded_from_nsfont = false;
        if let Ok(output) = std::process::Command::new("/usr/bin/osascript")
            .args([
                "-l",
                "JavaScript",
                "-e",
                r#"ObjC.import("AppKit"); var list = ObjC.unwrap($.NSFontManager.sharedFontManager.availableFontFamilies); var out = []; for (var i = 0; i < list.length; i++) { out.push(ObjC.unwrap(list[i])); } out.join("\n");"#,
            ])
            .output()
        {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                for line in text.lines() {
                    let name = line.trim();
                    let lower = name.to_ascii_lowercase();
                    if !name.is_empty()
                        && !name.starts_with('.')
                        && !lower.contains("lastresort")
                        && !lower.contains("emoji")
                        && !lower.contains("dingbats")
                        && !lower.contains("wingdings")
                        && !lower.contains("webdings")
                    {
                        fonts.insert(name.to_string());
                        loaded_from_nsfont = true;
                    }
                }
            }
        }

        // 2. 回退：若 osascript 不可用，则扫描系统字体目录与用户字体目录 ~/Library/Fonts
        if !loaded_from_nsfont {
            let mut font_dirs = vec![
                std::path::PathBuf::from("/Library/Fonts"),
                std::path::PathBuf::from("/System/Library/Fonts"),
                std::path::PathBuf::from("/System/Library/Fonts/Supplemental"),
            ];
            if let Ok(home) = std::env::var("HOME") {
                if !home.trim().is_empty() {
                    font_dirs.push(std::path::PathBuf::from(home).join("Library/Fonts"));
                }
            }
            for dir in &font_dirs {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if !path.is_file() {
                            continue;
                        }
                        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                        if !matches!(ext.as_str(), "ttf" | "otf" | "ttc" | "dfont") {
                            continue;
                        }
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            let lower = stem.to_ascii_lowercase();
                            if !stem.starts_with('.')
                                && !stem.starts_with("SFNS")
                                && !lower.contains("lastresort")
                                && !lower.contains("emoji")
                                && !lower.contains("dingbats")
                                && !lower.contains("wingdings")
                                && !lower.contains("webdings")
                            {
                                fonts.insert(stem.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    let mut list: Vec<String> = fonts.into_iter().collect();
    let priority: &[&str] = if cfg!(target_os = "linux") {
        &[
            "Noto Sans CJK SC",
            "Noto Sans SC",
            "Source Han Sans CN",
            "思源黑体",
            "WenQuanYi Micro Hei",
            "HarmonyOS Sans SC",
            "霞鹜文楷",
            "LXGW WenKai",
            "DejaVu Sans",
            "Noto Sans Mono",
            "Fira Code",
            "JetBrains Mono",
        ]
    } else if cfg!(target_os = "macos") {
        &[
            "PingFang SC",
            "Hiragino Sans GB",
            "SF Pro",
            "思源黑体",
            "Source Han Sans CN",
            "霞鹜文楷",
            "LXGW WenKai",
            "Menlo",
            "Monaco",
            "Fira Code",
            "JetBrains Mono",
        ]
    } else {
        &[
            "Microsoft YaHei UI",
            "Microsoft YaHei",
            "Segoe UI",
            "HarmonyOS Sans SC",
            "LXGW WenKai",
            "霞鹜文楷",
            "PingFang SC",
            "DengXian",
            "思源黑体",
            "Source Han Sans CN",
            "Fira Code",
            "JetBrains Mono",
            "Cascadia Code",
        ]
    };

    list.sort_by(|a, b| {
        let a_pos = priority.iter().position(|&x| x == a.as_str()).unwrap_or(usize::MAX);
        let b_pos = priority.iter().position(|&x| x == b.as_str()).unwrap_or(usize::MAX);
        a_pos.cmp(&b_pos).then_with(|| a.to_lowercase().cmp(&b.to_lowercase()))
    });

    list
}

/// 根据不同的输入方案动态检测并提取其特色功能与快捷指令
pub fn detect_schema_features(user_dir: &str, schema_id: &str) -> Vec<SchemeFeatureItem> {
    let mut features = Vec::new();
    let u_path = Path::new(user_dir);
    let mut target_file = u_path.join(format!("{}.schema.yaml", schema_id));
    
    // 如果直接在根目录没找到，搜索 user_path 合法子目录（严格跳过 build、backup、sync 等）
    if !target_file.exists() {
        if let Ok(entries) = fs::read_dir(u_path) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let d_name = entry.file_name().to_string_lossy().to_string();
                    if ["build", "backup", "sync", ".git", "opencc", "trash"].contains(&d_name.as_str()) {
                        continue;
                    }
                    let sub_target = entry.path().join(format!("{}.schema.yaml", schema_id));
                    if sub_target.exists() {
                        target_file = sub_target;
                        break;
                    }
                }
            }
        }
    }

    // 读取 schema 内容以进行模式识别
    let content = if target_file.exists() {
        fs::read_to_string(&target_file).unwrap_or_default()
    } else {
        let (root, _, _) = crate::detector::detect_weasel_paths();
        let mut c = String::new();
        if let Some(r) = root {
            let p = Path::new(&r).join("data").join(format!("{}.schema.yaml", schema_id));
            if p.exists() {
                c = fs::read_to_string(&p).unwrap_or_default();
            }
        }
        c
    };

    let sid = schema_id.to_lowercase();
    let is_frost = sid.contains("frost");
    let is_mint = sid.contains("mint");
    let is_wanxiang = sid.contains("wanxiang");
    let is_ice = sid.contains("ice");

    // 1. 符号与表情引导 (symbols)
    if is_frost || is_ice || (content.contains("symbols_v") || (content.contains("punct:") && content.contains("^v"))) {
        features.push(SchemeFeatureItem {
            trigger: "v + 字母 / 编码".to_string(),
            name: "全能符号与 Emoji 表情引导".to_string(),
            description: "输入字母 v 作为引导前缀，可快速呼出分类符号与丰富 Emoji 表情包，无需来回切换输入法状态。".to_string(),
            example: "输入 vbq ➔ 😄 🐱 🎉；输入 vfh ➔ ✦ ★ ☞；输入 vsx ➔ ± × ÷ √；输入 v1~v9 ➔ 分类符号库".to_string(),
            category: "symbols".to_string(),
        });
    } else if is_mint || content.contains("symbols.yaml") {
        features.push(SchemeFeatureItem {
            trigger: "/ + 字母或数字 / 大写 VV".to_string(),
            name: "分类符号输入与颜文字 (薄荷)".to_string(),
            description: "薄荷拼音采用斜杠 / 作为分类符号呼出前缀，支持数十种分类；大写 VV 可直接呼出丰富的二次元颜文字。".to_string(),
            example: "输入 /bq ➔ 😄 🎉；输入 /fh ➔ ✦ ★ ☞；输入 /sx ➔ ± × ÷ √；输入 VV ➔ (๑•̀ㅂ•́)و✧ (颜文字)".to_string(),
            category: "symbols".to_string(),
        });
    } else if is_wanxiang || content.contains("super_symbols") {
        features.push(SchemeFeatureItem {
            trigger: "/sym / /emoji / /+编码".to_string(),
            name: "超级符号库与语义化 Emoji (万象)".to_string(),
            description: "万象拼音提供精准且支持模糊搜索的超级符号与 Emoji 库，支持英文名称点分检索或问号模糊搜索。".to_string(),
            example: "输入 /sym.arrow.r.double ➔ ⇒；输入 /sym?arrow ➔ 模糊搜索箭头；输入 /emoji.apple.red ➔ 🍎".to_string(),
            category: "symbols".to_string(),
        });
    } else if content.contains("punct:") || content.contains("punct_translator") {
        features.push(SchemeFeatureItem {
            trigger: "/ + 字母或编码".to_string(),
            name: "快捷符号引导".to_string(),
            description: "以斜杠 / 作为符号识别前缀，快速输入常用特殊符号与标点。".to_string(),
            example: "输入 /0~/9 ➔ 序号符号；输入 /fh ➔ 常用符号".to_string(),
            category: "symbols".to_string(),
        });
    }

    // 2. 拆字反查与笔画查字 (lookup)
    if is_mint || (content.contains("wubi98_mint") && content.contains("stroke")) {
        features.push(SchemeFeatureItem {
            trigger: "Uu(拆字) / Ui(笔画) / Uw(五笔)".to_string(),
            name: "三合一反查体系（拆字·笔画·五笔）".to_string(),
            description: "薄荷拼音内置独立前缀反查体系：Uu 引导部件拆字，Ui 引导横竖撇捺折笔画反查，Uw 引导 98 五笔反查，Uc 引导 Unicode 编码。".to_string(),
            example: "输入 Uushuimu ➔ 淼 (miǎo)；输入 Uihspnz ➔ 笔画查字 (h横 s竖 p撇 n捺 z折)；输入 Uwaaa ➔ 五笔反查".to_string(),
            category: "lookup".to_string(),
        });
    } else if is_frost || (content.contains("radical_lookup") && content.contains("frost_aux")) {
        features.push(SchemeFeatureItem {
            trigger: "u(拆字) / `(辅码查字)".to_string(),
            name: "部件拆字反查与墨奇辅码定位 (白霜)".to_string(),
            description: "遇到不会读的生僻汉字时，小写字母 u 加部件拼音进行拆字反查并获取拼音；反引号 ` 可进行单字与词组墨奇辅码反查。".to_string(),
            example: "输入 ushui ➔ 氵；输入 ushuimu ➔ 淼 (miǎo)；输入 uniaoniao ➔ 䲥；单字后打 ` 快速按辅码筛选".to_string(),
            category: "lookup".to_string(),
        });
    } else if is_wanxiang || content.contains("wanxiang_reverse") {
        features.push(SchemeFeatureItem {
            trigger: "`+笔画拼音 / ``(自造词)".to_string(),
            name: "反引号拆字笔画反查与实时造词 (万象)".to_string(),
            description: "万象拼音使用反引号 ` 引导部件拆分与笔画反查（hspnz），支持声调反查；双反引号 `` 引导即时自造词模式。".to_string(),
            example: "输入 `hspnz ➔ 笔画查字；输入 `shuimu ➔ 淼；输入 `` ➔ 进入万象即时自造词模式".to_string(),
            category: "lookup".to_string(),
        });
    } else if content.contains("radical_lookup") || content.contains("uU") || content.contains("^u") || is_ice {
        features.push(SchemeFeatureItem {
            trigger: "uU + 部件拼音/笔画".to_string(),
            name: "部件拆字反查与生僻字笔画查找".to_string(),
            description: "遇到不会读的生僻汉字时，可通过部件拼音拼装（拆字反查）或横竖撇捺折笔画快速查字并获得拼音注音。注意引导码为小写 u 加大写 U。".to_string(),
            example: "输入 uUshuimu ➔ 淼 (miǎo)；输入 uUniaoniao ➔ 䲥；输入 uU+hspnz ➔ 笔画查字 (h横 s竖 p撇 n捺 z折)".to_string(),
            category: "lookup".to_string(),
        });
    }

    // 3. 日期、时间、星期动态输入 (date_time)
    if is_mint || is_wanxiang || content.contains("shijian_keys") {
        features.push(SchemeFeatureItem {
            trigger: "orq / /rq / osj / /sj / oxq / /xq".to_string(),
            name: "动态日期、时间与星期 (o 或 / 引导)".to_string(),
            description: "为避免与普通全拼候选冲突，采用 o 或 / 作为前缀引导键，实时输出系统公历年月日、时分秒、星期及时间戳。".to_string(),
            example: "输入 orq 或 /rq ➔ 2026-10-04；输入 osj 或 /sj ➔ 11:30:00；输入 oxq 或 /xq ➔ 星期日；输入 odt ➔ 日期时间".to_string(),
            category: "date_time".to_string(),
        });
    } else if is_frost || is_ice || content.contains("date_translator") || content.contains("date") {
        features.push(SchemeFeatureItem {
            trigger: "rq / sj / xq / dt / ts".to_string(),
            name: "动态当前公历日期、时间与星期".to_string(),
            description: "实时读取系统时钟，一键输出当前年月日、时分秒以及星期，支持多种格式自动候选。".to_string(),
            example: "输入 rq ➔ 2026-10-04 / 2026年10月4日；输入 sj ➔ 11:30 / 11:30:18；输入 xq ➔ 星期日；输入 dt ➔ ISO 8601".to_string(),
            category: "date_time".to_string(),
        });
    }

    // 4. 农历、节气与干支纪年 (date_time)
    if is_mint {
        features.push(SchemeFeatureItem {
            trigger: "onl / /nl / ojq / ojr / N+年月日".to_string(),
            name: "传统农历、二十四节气与节日转换 (薄荷)".to_string(),
            description: "支持 onl 或 /nl 快捷输入当天农历月日与干支；ojq/ojr 输入节气节日；输入大写 N 加公历数字直接公历反查农历。".to_string(),
            example: "输入 onl 或 /nl ➔ 丙午年八月二十四；输入 ojq ➔ 寒露；输入 N20250315 ➔ 农历二月十六".to_string(),
            category: "date_time".to_string(),
        });
    } else if is_wanxiang {
        features.push(SchemeFeatureItem {
            trigger: "/nl / onl / /jq / /jr / N+年月日".to_string(),
            name: "农历历法、节气及日期间隔计算 (万象)".to_string(),
            description: "支持输入 /nl 或 onl 获取农历、节气与节日；大写 N 支持公历转农历，更支持日期间隔跨度动态计算！".to_string(),
            example: "输入 /nl ➔ 丙午年八月二十四；输入 N20250315 ➔ 乙巳年二月十六；输入 N20240101-20241231 ➔ 计算天数间隔".to_string(),
            category: "date_time".to_string(),
        });
    } else if is_frost || is_ice || content.contains("lunar") {
        features.push(SchemeFeatureItem {
            trigger: "nl / N+年月日数字".to_string(),
            name: "农历传统历法、节气与干支换算".to_string(),
            description: "支持输入 nl 直接得到当天的农历月日、干支年份与二十四节气；输入大写 N 加公历数字更可直接公历反查农历。".to_string(),
            example: "输入 nl ➔ 丙午年八月二十四 / 寒露；输入 N20240210 ➔ 甲辰年正月初一".to_string(),
            category: "date_time".to_string(),
        });
    }

    // 5. 大写数字与人民币金额转换 (tools)
    if content.contains("number_translator") || content.contains("number_conversion") || content.contains("^R") || is_ice || is_frost || is_mint || is_wanxiang {
        features.push(SchemeFeatureItem {
            trigger: "R + 数字 / 小数点".to_string(),
            name: "中文大写数字与人民币财务大写转换".to_string(),
            description: "大写字母 R 引导任意数字或带小数点的金额，自动精准生成大写数字、财务报销人民币大写及千分位读法。".to_string(),
            example: "输入 R12345.67 ➔ 壹万贰仟叁佰肆拾伍元陆角柒分；输入 R2026 ➔ 二〇二六 / 贰仟零贰拾陆".to_string(),
            category: "tools".to_string(),
        });
    }

    // 6. 简易计算器求值 (tools)
    if is_frost || content.contains("calculator: \"^[Vv]") {
        features.push(SchemeFeatureItem {
            trigger: "v / V + 四则算式".to_string(),
            name: "行内即时简易计算器 (白霜)".to_string(),
            description: "以小写 v 或大写 V 为前缀输入四则运算表达式，输入法在候选框中直接计算并输出算式结果。".to_string(),
            example: "输入 v(128+256)*4 ➔ 1536 / (128+256)*4=1536".to_string(),
            category: "tools".to_string(),
        });
    } else if is_mint || content.contains("expression: \"^=") || content.contains("mint_calculator_translator") {
        features.push(SchemeFeatureItem {
            trigger: "= + 四则算式".to_string(),
            name: "等号行内即时表达式计算器 (薄荷)".to_string(),
            description: "以等号 = 为前缀输入数学算式，薄荷输入法将通过 Lua 动态求值引擎即时计算出算式结果。".to_string(),
            example: "输入 =(128+256)*4 ➔ 1536".to_string(),
            category: "tools".to_string(),
        });
    } else if is_wanxiang || content.contains("super_calculator") {
        features.push(SchemeFeatureItem {
            trigger: "V + 复杂数学表达式".to_string(),
            name: "超级科学计算器 (万象)".to_string(),
            description: "大写 V 引导超级计算引擎，除基础加减乘除外，更支持三角函数、平方根、圆周率、进制转换等科学计算。".to_string(),
            example: "输入 V(128+256)*4 ➔ 1536；输入 Vsqrt(1024) ➔ 32；输入 Vsin(pi/2) ➔ 1".to_string(),
            category: "tools".to_string(),
        });
    } else if is_ice || content.contains("calc_translator") || content.contains("^cC") {
        features.push(SchemeFeatureItem {
            trigger: "cC + 四则算式".to_string(),
            name: "行内即时简易计算器".to_string(),
            description: "以 cC 为前缀输入四则运算表达式，输入法在候选框中直接计算并输出算式结果，支持括号与常用数学符号。".to_string(),
            example: "输入 cC(128+256)*4 ➔ 1536 / (128+256)*4=1536".to_string(),
            category: "tools".to_string(),
        });
    }

    // 7. Markdown 快捷格式化 (仅雾凇拼音具备)
    if is_ice || content.contains("markdown_translator") || content.contains("mD") || content.contains("Md") {
        features.push(SchemeFeatureItem {
            trigger: "mD / Md".to_string(),
            name: "Markdown 常用语法与代码块快速输入".to_string(),
            description: "快速插入 Markdown 标题、多语言代码块、超链接、加粗引用等常用语法片段，大幅提升技术写作排版效率。".to_string(),
            example: "输入 mD ➔ ```language\\n\\n``` / [LinkText](url) / **加粗**".to_string(),
            category: "markdown".to_string(),
        });
    }

    // 8. Unicode 编码直出 (tools)
    if is_mint || content.contains("unicode: \"^Uc") {
        features.push(SchemeFeatureItem {
            trigger: "Uc + 16进制编码".to_string(),
            name: "Unicode 字符编码直接输出 (薄荷)".to_string(),
            description: "薄荷拼音采用 Uc 作为 Unicode 识别前缀，输入 16 进制字符码位直接打印字符。".to_string(),
            example: "输入 Uc4e2d ➔ 中；输入 Uc1f600 ➔ 😀".to_string(),
            category: "tools".to_string(),
        });
    } else if is_wanxiang || content.contains("unicode_conversion") {
        features.push(SchemeFeatureItem {
            trigger: "U + 编码 / Ctrl+U 逆查".to_string(),
            name: "Unicode 编码互转与反查 (万象)".to_string(),
            description: "大写 U 引导十六进制/十进制/二进制输出对应字符；候选激活时按 Ctrl+U 即可快速逆查该字 Unicode 码位。".to_string(),
            example: "输入 U4e2d ➔ 中；按 Ctrl+U ➔ 候选窗显示该字符的 Unicode 码位详情".to_string(),
            category: "tools".to_string(),
        });
    } else if is_frost || is_ice || content.contains("unicode") || content.contains("^U") {
        features.push(SchemeFeatureItem {
            trigger: "U + 16进制编码".to_string(),
            name: "Unicode 字符编码直接输出".to_string(),
            description: "大写 U 前缀加上 16 进制字符码位，即可直接将该 Unicode 码位所对应的文字或特殊图形字符打印上屏。".to_string(),
            example: "输入 U4e2d ➔ 中；输入 U1f600 ➔ 😀".to_string(),
            category: "tools".to_string(),
        });
    }

    // 9. UUID / 随机工具 (tools)
    if is_wanxiang || content.contains("random_tools") {
        features.push(SchemeFeatureItem {
            trigger: "/uuid / /uuidq / /ulid / /password".to_string(),
            name: "万象随机工具箱 (UUID / ULID / 密码)".to_string(),
            description: "万象拼音内置全能随机工具：生成标准 UUID v4、时间戳排序 UUID v7、ULID 以及高强度随机防破解密码。".to_string(),
            example: "输入 /uuid ➔ 4e729ef7-bc03-477d-949a-714182aaf071；输入 /uuidq ➔ UUIDv7；输入 /password ➔ 强密码".to_string(),
            category: "tools".to_string(),
        });
    } else if is_ice || (content.contains("uuid") && !is_frost && !is_mint) {
        features.push(SchemeFeatureItem {
            trigger: "uuid".to_string(),
            name: "随机标准 UUID / GUID 生成".to_string(),
            description: "输入 uuid 直接在候选词第一项生成全新随机的标准版本 UUID（小写 / 大写可选）。".to_string(),
            example: "输入 uuid ➔ 4e729ef7-bc03-477d-949a-714182aaf071".to_string(),
            category: "tools".to_string(),
        });
    }

    // 10. 方案专属独有特色项 (assist & tools)
    if is_frost {
        features.push(SchemeFeatureItem {
            trigger: "Ctrl+E (中英即时互译)".to_string(),
            name: "候选词中英双语即时翻译 (白霜特色)".to_string(),
            description: "在打字过程中按下 Ctrl+E 快捷键即可实时开启/关闭翻译提示。开启后候选单字旁边将展示英文释义（白霜原案仅限单字）。".to_string(),
            example: "按 Ctrl+E 开启 ➔ 输入「我」候选旁提示「I / me」".to_string(),
            category: "assist".to_string(),
        });
    } else if is_mint {
        features.push(SchemeFeatureItem {
            trigger: "[ 首字 / ] 尾字".to_string(),
            name: "以词定字快速输出单字".to_string(),
            description: "遇到难找的单字时，先打出包含该字的常用词组，按 [ 键直接上屏首字，按 ] 键直接上屏尾字。".to_string(),
            example: "输入 「繁华」 后按 [ ➔ 直接上屏 「繁」".to_string(),
            category: "tools".to_string(),
        });
        features.push(SchemeFeatureItem {
            trigger: "Ctrl+Shift+E / Ctrl+Shift+1".to_string(),
            name: "Emoji 与简繁快捷键即时切换".to_string(),
            description: "按 Ctrl+Shift+E 快速开关 Emoji 滤镜；候选菜单下按 Ctrl+Shift+1 快速切换简体繁体。".to_string(),
            example: "按快捷键 ➔ 瞬间切换简繁体状态与表情包候选".to_string(),
            category: "tools".to_string(),
        });
    } else if is_wanxiang {
        features.push(SchemeFeatureItem {
            trigger: "Ctrl+G (规范字集/全字集)".to_string(),
            name: "规范字符集过滤 / 大小字集实时切换 (万象特色)".to_string(),
            description: "在打字过程中按下 Ctrl+G 快捷键，可实时在【小字集】（8105现代汉语通用规范汉字，过滤冷僻生僻字）与【大字集】（放行全部超大字表生僻汉字）之间一键切换。".to_string(),
            example: "打字时按 Ctrl+G ➔ 提示【大字集 / 小字集】，兼顾日常常用词纯净度与生僻字罕见字输入需求".to_string(),
            category: "tools".to_string(),
        });
        features.push(SchemeFeatureItem {
            trigger: "Ctrl+E (中英双向翻译)".to_string(),
            name: "中英双向即时互译模式 (万象特色)".to_string(),
            description: "在打字过程中按下 Ctrl+E 快捷键，可实时开启或退出双向翻译提示。开启后候选词后方将实时附带英文翻译或中文释义。".to_string(),
            example: "按 Ctrl+E 开启 ➔ 输入中文候选词后方提示英文，输入英文候选词后方提示中文释义".to_string(),
            category: "assist".to_string(),
        });
        features.push(SchemeFeatureItem {
            trigger: "/zrm / /flypy / /mspy / /pinyin".to_string(),
            name: "输入代码即时切换双拼/全拼方案 (万象特色)".to_string(),
            description: "无需进入 Rime 菜单，在任意输入窗口直接输入方案代号（如 /zrm、/flypy、/mspy、/pinyin）即可切换双拼布局或全拼（仅 Base / Pro 版内置 set_input_types Lua）。注意：/wx 为查看万象版本号指令。".to_string(),
            example: "输入 /flypy ➔ 切为小鹤双拼；输入 /zrm ➔ 切为自然码；输入 /pinyin ➔ 切为全拼".to_string(),
            category: "tools".to_string(),
        });
        features.push(SchemeFeatureItem {
            trigger: "Ctrl+J / Ctrl+K / Ctrl+P / Ctrl+0".to_string(),
            name: "候选词手动位移与一键置顶 (万象特色)".to_string(),
            description: "高亮候选词时，使用快捷键直接调整其在候选栏中的位置，永久自定义词频顺序。".to_string(),
            example: "Ctrl+J 左移一位；Ctrl+K 右移一位；Ctrl+P 强行置顶；Ctrl+0 恢复默认".to_string(),
            category: "assist".to_string(),
        });
        features.push(SchemeFeatureItem {
            trigger: "Ctrl + 1~0".to_string(),
            name: "句子局部前 N 字快速提交 (万象特色)".to_string(),
            description: "打出长句子时，直接按 Ctrl+1~0 只提交前 N 个字，后续编码继续编辑，分词极其灵活。".to_string(),
            example: "输入长句时按 Ctrl+3 ➔ 仅上屏前 3 个字".to_string(),
            category: "tools".to_string(),
        });
    }

    features
}

pub fn scan_installed_dicts(user_dir: &str) -> Vec<DictFileInfo> {
    let mut dicts = Vec::new();
    let u_path = Path::new(user_dir);
    if !u_path.exists() {
        return dicts;
    }

    let known_descs: std::collections::HashMap<&str, &str> = [
        ("custom_phrase.txt", "用户自定义短语与快捷输入文本（单字、短语、特殊符号）"),
        // 雾凇拼音核心与扩展
        ("rime_ice.dict.yaml", "雾凇拼音核心主词库入口清单"),
        ("cn_dicts/8105.dict.yaml", "通用规范汉字表常用字 (8105 字)"),
        ("cn_dicts/base.dict.yaml", "核心汉语基础词库（高频现代词）"),
        ("cn_dicts/ext.dict.yaml", "扩展词库（网络流行词、成语、术语）"),
        ("cn_dicts/tencent.dict.yaml", "腾讯词向量扩展词库"),
        ("cn_dicts/41448.dict.yaml", "大字表超大字符集全字表 (41448 字)"),
        ("cn_dicts/others.dict.yaml", "诗词、文言文及补充词库"),
        ("en_dicts/en.dict.yaml", "英文核心基础词库"),
        ("en_dicts/en_ext.dict.yaml", "英文扩展词汇词库"),
        // 白霜拼音核心与专库 (dicts/ 目录)
        ("rime_frost.dict.yaml", "白霜拼音核心主词典清单"),
        ("dicts/8105.dict.yaml", "白霜通用规范汉字表 (8105 字)"),
        ("dicts/base.dict.yaml", "白霜基础词库（现代汉语常用词汇）"),
        ("dicts/ext.dict.yaml", "白霜扩展词库（网络新词、科技流行语）"),
        ("dicts/tencent.dict.yaml", "白霜腾讯词向量高频词库"),
        ("dicts/41448.dict.yaml", "白霜大字表超大生僻字全字表 (41448 字)"),
        ("dicts/chengyu.dict.yaml", "白霜四字成语与经典典故词库"),
        ("dicts/idiom.dict.yaml", "白霜熟语、俗语、惯用语句库"),
        ("dicts/poetry.dict.yaml", "白霜历代诗词名篇精选名句库"),
        ("dicts/others.dict.yaml", "白霜诗词文言文与杂项词汇"),
        // 薄荷拼音核心与专库
        ("rime_mint.dict.yaml", "薄荷拼音核心主词库入口"),
        ("dicts/rime_mint.base.dict.yaml", "薄荷拼音汉语基础常用字词库"),
        ("dicts/rime_mint.ext.dict.yaml", "薄荷拼音网络流行词扩展库"),
        ("dicts/rime_mint.extended.dict.yaml", "薄荷扩展词典入口清单"),
        ("dicts/custom_simple.dict.yaml", "薄荷用户常用自定义轻量词库"),
        ("dicts/rime_mint_word.dict.yaml", "薄荷拼音特色词汇与专有名词"),
        ("dicts/luna_pinyin.bopomofo.dict.yaml", "薄荷注音与全拼兼容词库"),
        // 万象拼音核心与专库 (万象分层架构)
        ("wanxiang.dict.yaml", "万象拼音全功能核心主词典"),
        ("wanxiang_traditional.dict.yaml", "万象拼音繁体专用词典"),
        ("wanxiang_chengyu.dict.yaml", "万象成语典故与典籍词库"),
        ("wanxiang_idiom.dict.yaml", "万象俗语、名言名句库"),
        ("wanxiang_poetry.dict.yaml", "万象唐诗宋词文言文名句词库"),
        ("wanxiang_wubi.dict.yaml", "万象五笔字根拆字与辅助反查词库"),
        ("wanxiang_chaifen.dict.yaml", "万象汉字部件拆解拼音词库"),
    ].into_iter().collect();

    // 1. 优先扫描用户短语文件 custom_phrase.txt 与双拼短语 custom_phrase_double.txt
    let cp = u_path.join("custom_phrase.txt");
    if cp.exists() {
        let meta = fs::metadata(&cp).ok();
        let size_kb = meta.map(|m| (m.len() as f64) / 1024.0).unwrap_or(0.0);
        dicts.push(DictFileInfo {
            name: "custom_phrase.txt".to_string(),
            relative_path: "custom_phrase.txt".to_string(),
            full_path: cp.to_string_lossy().to_string(),
            size_kb: (size_kb * 10.0).round() / 10.0,
            description: "用户自定义短语与快捷输入条目（全拼输入方案）".to_string(),
            is_user_dict: true,
        });
    }

    let cpd = u_path.join("custom_phrase_double.txt");
    if cpd.exists() {
        let meta = fs::metadata(&cpd).ok();
        let size_kb = meta.map(|m| (m.len() as f64) / 1024.0).unwrap_or(0.0);
        dicts.push(DictFileInfo {
            name: "custom_phrase_double.txt".to_string(),
            relative_path: "custom_phrase_double.txt".to_string(),
            full_path: cpd.to_string_lossy().to_string(),
            size_kb: (size_kb * 10.0).round() / 10.0,
            description: "用户自定义短语（双拼方案专用，如小鹤双拼、自然码、微软双拼等）".to_string(),
            is_user_dict: true,
        });
    }

    // 2. 扫描词库目录 (全面覆盖：根目录, cn_dicts, en_dicts, dicts, cn_dicts_cell, cn_dicts_common, cn_dicts_wb, others, custom_dicts)
    let check_dirs = vec![
        u_path.to_path_buf(),
        u_path.join("cn_dicts"),
        u_path.join("en_dicts"),
        u_path.join("dicts"),
        u_path.join("cn_dicts_cell"),
        u_path.join("cn_dicts_common"),
        u_path.join("cn_dicts_wb"),
        u_path.join("others"),
        u_path.join("opencc"),
        u_path.join("custom_dicts"),
    ];

    for dir in check_dirs {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let fname = path.file_name().and_then(|f| f.to_str()).unwrap_or_default();
                    if (fname.ends_with(".dict.yaml") || (fname.ends_with(".txt") && fname != "custom_phrase.txt" && fname != "custom_phrase_double.txt"))
                        && !fname.starts_with('.') {
                        let rel_path = path.strip_prefix(u_path)
                            .map(|p| p.to_string_lossy().replace('\\', "/"))
                            .unwrap_or_else(|_| fname.to_string());
                        
                        let maybe_desc = known_descs.get(rel_path.as_str())
                            .or_else(|| known_descs.get(fname))
                            .copied();

                        let is_known_dir = rel_path.starts_with("cn_dicts/")
                            || rel_path.starts_with("en_dicts/")
                            || rel_path.starts_with("dicts/")
                            || rel_path.starts_with("cn_dicts_cell/")
                            || rel_path.starts_with("cn_dicts_common/")
                            || rel_path.starts_with("cn_dicts_wb/")
                            || rel_path.starts_with("others/");
                        let is_schema_core_dict = fname.starts_with("rime_ice")
                            || fname.starts_with("rime_frost")
                            || fname.starts_with("rime_mint")
                            || fname.starts_with("wanxiang");
                        let is_custom_dir = rel_path.starts_with("custom_dicts/");
                        let is_user = fname.contains("user") || fname.contains("custom") || is_custom_dir;

                        // 保留已知主流词库目录、各方案主词典与用户自定义词库
                        if maybe_desc.is_none() && !is_known_dir && !is_schema_core_dict && !is_user {
                            continue;
                        }

                        let desc = maybe_desc.unwrap_or_else(|| {
                            if rel_path.starts_with("cn_dicts_cell/") {
                                "万象专业分类细胞词库"
                            } else if rel_path.starts_with("cn_dicts_common/") {
                                "万象通用汉语拼音词典"
                            } else if rel_path.starts_with("cn_dicts_wb/") {
                                "万象五笔/拼音混合辅助词典"
                            } else if rel_path.starts_with("dicts/") {
                                "拼音方案专属扩展词典"
                            } else if rel_path.starts_with("cn_dicts/") || rel_path.starts_with("en_dicts/") {
                                "方案核心扩展词库"
                            } else if is_custom_dir {
                                "用户自定义扩展词库文件"
                            } else {
                                "用户扩展词库文件"
                            }
                        });

                        let size_kb = entry.metadata().map(|m| (m.len() as f64) / 1024.0).unwrap_or(0.0);
                        dicts.push(DictFileInfo {
                            name: fname.to_string(),
                            relative_path: rel_path,
                            full_path: path.to_string_lossy().to_string(),
                            size_kb: (size_kb * 10.0).round() / 10.0,
                            description: desc.to_string(),
                            is_user_dict: fname == "custom_phrase.txt" || fname == "custom_phrase_double.txt" || is_user,
                        });
                    }
                }
            }
        }
    }

    // 按照是否为用户词库和路径排序
    dicts.sort_by(|a, b| b.is_user_dict.cmp(&a.is_user_dict).then_with(|| a.relative_path.cmp(&b.relative_path)));
    dicts
}

/// 解析 Rime 词典 import_tables 下的一行
/// 支持识别启用（`- table`）、停用（`# - table`）、以及行内注释
/// 且能自愈历史损坏（如无 '#' 分隔的行内注释），确保 table 名绝对纯净不带注释与空格
/// 返回: Option<(is_enabled, clean_table_name, inline_comment)>
pub fn parse_import_table_line(raw_line: &str) -> Option<(bool, String, String)> {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() {
        return None;
    }

    let (is_enabled, remainder) = if trimmed.starts_with("- ") || trimmed.starts_with('-') {
        (true, trimmed.trim_start_matches('-').trim())
    } else if trimmed.starts_with("# -") || trimmed.starts_with("#-") {
        (false, trimmed.trim_start_matches('#').trim().trim_start_matches('-').trim())
    } else {
        return None;
    };

    if remainder.is_empty() {
        return None;
    }

    let (table_raw, inline_comment) = if let Some((left, right)) = remainder.split_once('#') {
        (left.trim(), right.trim().to_string())
    } else {
        let mut parts = remainder.split_whitespace();
        if let Some(first) = parts.next() {
            let rest: Vec<&str> = parts.collect();
            (first, rest.join(" "))
        } else {
            (remainder, String::new())
        }
    };

    let table_name = table_raw.trim().trim_matches(['\'', '\"']).to_string();
    if table_name.is_empty() {
        return None;
    }

    // Rime table 名必须为合法的路径或标号（ASCII），不能包含空格或中文字符
    if table_name.chars().any(|c| c.is_whitespace() || !c.is_ascii()) {
        return None;
    }

    Some((is_enabled, table_name, inline_comment))
}

/// 将带声调的拼音音节剥离为无声调小写 ASCII（ü/ǖǘǚǜ/u: 统一映射为 v）
pub fn strip_pinyin_tones(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'ā' | 'á' | 'ǎ' | 'à' | 'Ā' | 'Á' | 'Ǎ' | 'À' => out.push('a'),
            'ē' | 'é' | 'ě' | 'è' | 'Ē' | 'É' | 'Ě' | 'È' | 'ê' => out.push('e'),
            'ī' | 'í' | 'ǐ' | 'ì' | 'Ī' | 'Í' | 'Ǐ' | 'Ì' => out.push('i'),
            'ō' | 'ó' | 'ǒ' | 'ò' | 'Ō' | 'Ó' | 'Ǒ' | 'Ò' => out.push('o'),
            'ū' | 'ú' | 'ǔ' | 'ù' | 'Ū' | 'Ú' | 'Ǔ' | 'Ù' => out.push('u'),
            'ǖ' | 'ǘ' | 'ǚ' | 'ǜ' | 'ü' | 'Ǖ' | 'Ǘ' | 'Ǚ' | 'Ǜ' | 'Ü' => out.push('v'),
            'ń' | 'ň' | 'ǹ' | 'Ń' | 'Ň' | 'Ǹ' => out.push('n'),
            'ḿ' | 'Ḿ' => out.push('m'),
            other => {
                for lc in other.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    if out.contains("u:") {
        out.replace("u:", "v")
    } else {
        out
    }
}

/// 判断拼音字符串是否已包含声调符号
pub fn has_pinyin_tone_mark(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            'ā' | 'á' | 'ǎ' | 'à'
                | 'ē' | 'é' | 'ě' | 'è'
                | 'ī' | 'í' | 'ǐ' | 'ì'
                | 'ō' | 'ó' | 'ǒ' | 'ò'
                | 'ū' | 'ú' | 'ǔ' | 'ù'
                | 'ǖ' | 'ǘ' | 'ǚ' | 'ǜ'
                | 'ń' | 'ň' | 'ǹ' | 'ḿ'
        )
    })
}

/// 万象拼音单字带调索引（源自 dicts/zi.dict.yaml）
pub struct WanxiangToneIndex {
    /// (汉字, 无调拼音) -> (最高频带调拼音, 词频权重)
    by_char_syllable: std::collections::HashMap<(char, String), (String, u64)>,
    /// 汉字 -> (最高频带调拼音, 词频权重)，用于无拼音列词条兜底
    by_char_best: std::collections::HashMap<char, (String, u64)>,
}

impl WanxiangToneIndex {
    pub fn load_from_path(path: &Path) -> Result<Self, String> {
        use std::io::{BufRead, BufReader};

        let file = fs::File::open(path)
            .map_err(|e| format!("无法打开万象单字声调表 {}: {}", path.display(), e))?;
        let reader = BufReader::new(file);

        let mut by_char_syllable: std::collections::HashMap<(char, String), (String, u64)> =
            std::collections::HashMap::with_capacity(65536);
        let mut by_char_best: std::collections::HashMap<char, (String, u64)> =
            std::collections::HashMap::with_capacity(32768);

        let mut in_body = false;
        let mut saw_yaml_header = false;

        for line_res in reader.lines() {
            let line = match line_res {
                Ok(l) => l,
                Err(_) => continue,
            };
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if !in_body {
                if trimmed == "---" {
                    saw_yaml_header = true;
                    continue;
                }
                if trimmed == "..." {
                    in_body = true;
                    continue;
                }
                if saw_yaml_header {
                    continue;
                }
                if trimmed.contains('\t') {
                    in_body = true;
                } else {
                    saw_yaml_header = true;
                    continue;
                }
            }

            let mut cols = trimmed.split('\t');
            let word = match cols.next() {
                Some(w) => w.trim(),
                None => continue,
            };
            let raw_code = match cols.next() {
                Some(c) => c.trim(),
                None => continue,
            };
            if word.is_empty() || raw_code.is_empty() {
                continue;
            }

            // 仅索引单字条目
            let mut chars = word.chars();
            let ch = match (chars.next(), chars.next()) {
                (Some(c), None) => c,
                _ => continue,
            };

            // 兼容万象 Pro：剥离辅助码 `;xxx` 仅保留纯带调拼音
            let toned = raw_code.split(';').next().unwrap_or(raw_code).trim();
            if toned.is_empty() || toned.contains(char::is_whitespace) {
                continue;
            }

            let weight = cols
                .next()
                .and_then(|w| w.trim().parse::<u64>().ok())
                .unwrap_or(0);

            let norm = strip_pinyin_tones(toned);
            if norm.is_empty() {
                continue;
            }

            let key = (ch, norm);
            match by_char_syllable.get_mut(&key) {
                Some(entry) => {
                    if weight > entry.1 {
                        entry.0 = toned.to_string();
                        entry.1 = weight;
                    }
                }
                None => {
                    by_char_syllable.insert(key, (toned.to_string(), weight));
                }
            }

            match by_char_best.get_mut(&ch) {
                Some(entry) => {
                    if weight > entry.1 {
                        entry.0 = toned.to_string();
                        entry.1 = weight;
                    }
                }
                None => {
                    by_char_best.insert(ch, (toned.to_string(), weight));
                }
            }
        }

        if by_char_syllable.is_empty() {
            return Err(format!("万象单字声调表 {} 未解析到有效条目", path.display()));
        }

        Ok(Self {
            by_char_syllable,
            by_char_best,
        })
    }

    pub fn load_from_user_dir(user_dir: &str) -> Option<Self> {
        let u_path = Path::new(user_dir);
        let candidates = [
            u_path.join("dicts").join("zi.dict.yaml"),
            u_path.join("zi.dict.yaml"),
        ];
        for cand in &candidates {
            if cand.exists() {
                if let Ok(idx) = Self::load_from_path(cand) {
                    return Some(idx);
                }
            }
        }
        None
    }

    pub fn lookup(&self, ch: char, toneless_syl: &str) -> Option<&str> {
        let norm = strip_pinyin_tones(toneless_syl);
        if let Some((toned, _)) = self.by_char_syllable.get(&(ch, norm.clone())) {
            return Some(toned.as_str());
        }
        let alt = match norm.as_str() {
            "lue" => Some("lve"),
            "nue" => Some("nve"),
            "lve" => Some("lue"),
            "nve" => Some("nue"),
            _ => None,
        };
        if let Some(alt_norm) = alt {
            if let Some((toned, _)) = self.by_char_syllable.get(&(ch, alt_norm.to_string())) {
                return Some(toned.as_str());
            }
        }
        None
    }

    pub fn lookup_best(&self, ch: char) -> Option<&str> {
        self.by_char_best.get(&ch).map(|(s, _)| s.as_str())
    }

    /// 检查音节是否为有效的无调拼音（如轻声 a/de/le/ma 等在 zi.dict.yaml 中存在的音节）
    pub fn is_valid_toneless_pinyin(&self, syl: &str) -> bool {
        let norm = strip_pinyin_tones(syl);
        self.by_char_syllable.keys().any(|(_, s)| s == &norm)
    }
}

/// 将词条拆分为用于与音节对齐的 token：连续 ASCII 字母/数字归为一个 token，其余每个字符独立一个 token
fn split_word_alignment_tokens(word: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut ascii_buf = String::new();
    for ch in word.chars() {
        if ch.is_ascii_alphanumeric() {
            ascii_buf.push(ch);
        } else {
            if !ascii_buf.is_empty() {
                tokens.push(std::mem::take(&mut ascii_buf));
            }
            if !ch.is_whitespace() {
                tokens.push(ch.to_string());
            }
        }
    }
    if !ascii_buf.is_empty() {
        tokens.push(ascii_buf);
    }
    tokens
}

/// 将单个无声调词库流式转换为万象拼音带声调词库（支持基于 mtime 的增量缓存）
pub fn convert_dict_for_wanxiang(
    src_path: &Path,
    dest_path: &Path,
    pack_name: &str,
    tone_index: &WanxiangToneIndex,
) -> Result<bool, String> {
    use std::io::{BufRead, BufReader, BufWriter, Write};

    // 增量缓存检查：目标文件已存在、非空且修改时间不早于源文件
    if dest_path.exists() {
        if let (Ok(src_meta), Ok(dest_meta)) = (fs::metadata(src_path), fs::metadata(dest_path)) {
            if dest_meta.len() > 0 {
                if let (Ok(src_mtime), Ok(dest_mtime)) = (src_meta.modified(), dest_meta.modified()) {
                    if dest_mtime >= src_mtime {
                        return Ok(false);
                    }
                }
            }
        }
    }

    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("创建万象转换词库目录失败: {}", e))?;
    }

    let src_file = fs::File::open(src_path)
        .map_err(|e| format!("打开源词库 {} 失败: {}", src_path.display(), e))?;
    let reader = BufReader::new(src_file);

    let tmp_path = dest_path.with_extension("yaml.tmp");
    let tmp_file = fs::File::create(&tmp_path)
        .map_err(|e| format!("创建万象转换临时文件 {} 失败: {}", tmp_path.display(), e))?;
    let mut writer = BufWriter::new(tmp_file);

    writeln!(
        writer,
        "# Rime dictionary (auto-converted with tones for Wanxiang by RimeTune)"
    )
    .and_then(|_| writeln!(writer, "# encoding: utf-8"))
    .and_then(|_| writeln!(writer, "---"))
    .and_then(|_| writeln!(writer, "name: {}", pack_name))
    .and_then(|_| writeln!(writer, "version: \"1.0\""))
    .and_then(|_| writeln!(writer, "sort: by_weight"))
    .and_then(|_| writeln!(writer, "..."))
    .map_err(|e| format!("写入万象词典头失败: {}", e))?;

    let mut in_body = false;
    let mut saw_header = false;

    for line_res in reader.lines() {
        let line = match line_res {
            Ok(l) => l,
            Err(_) => continue,
        };
        let trimmed = line.trim();
        if !in_body {
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if trimmed == "---" {
                saw_header = true;
                continue;
            }
            if trimmed == "..." {
                in_body = true;
                continue;
            }
            if saw_header {
                continue;
            }
            if trimmed.contains('\t') {
                in_body = true;
            } else {
                saw_header = true;
                continue;
            }
        }

        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let cols: Vec<&str> = line.split('\t').collect();
        let word = cols[0].trim();
        if word.is_empty() {
            continue;
        }

        let converted_code: String = if cols.len() >= 2 && !cols[1].trim().is_empty() {
            let raw_code = cols[1].trim();
            if has_pinyin_tone_mark(raw_code) {
                raw_code.to_string()
            } else {
                let raw_syls: Vec<&str> = raw_code.split_whitespace().collect();
                let word_chars: Vec<char> = word.chars().collect();
                if word_chars.len() == raw_syls.len() {
                    let mut out_syls = Vec::with_capacity(raw_syls.len());
                    for (ch, syl) in word_chars.iter().zip(raw_syls.iter()) {
                        if let Some(toned) = tone_index.lookup(*ch, syl) {
                            out_syls.push(toned.to_string());
                        } else {
                            out_syls.push((*syl).to_string());
                        }
                    }
                    out_syls.join(" ")
                } else {
                    let tokens = split_word_alignment_tokens(word);
                    if tokens.len() == raw_syls.len() {
                        let mut out_syls = Vec::with_capacity(raw_syls.len());
                        for (tok, syl) in tokens.iter().zip(raw_syls.iter()) {
                            let mut tchars = tok.chars();
                            if let (Some(ch), None) = (tchars.next(), tchars.next()) {
                                if !ch.is_ascii_alphanumeric() {
                                    if let Some(toned) = tone_index.lookup(ch, syl) {
                                        out_syls.push(toned.to_string());
                                        continue;
                                    }
                                }
                            }
                            out_syls.push((*syl).to_string());
                        }
                        out_syls.join(" ")
                    } else {
                        raw_code.to_string()
                    }
                }
            }
        } else {
            let tokens = split_word_alignment_tokens(word);
            let mut out_syls = Vec::with_capacity(tokens.len());
            let mut all_resolved = !tokens.is_empty();
            for tok in &tokens {
                if tok.chars().all(|c| c.is_ascii_alphanumeric()) {
                    out_syls.push(tok.to_ascii_lowercase());
                } else {
                    let mut tchars = tok.chars();
                    if let (Some(ch), None) = (tchars.next(), tchars.next()) {
                        if let Some(toned) = tone_index.lookup_best(ch) {
                            out_syls.push(toned.to_string());
                        } else {
                            all_resolved = false;
                            break;
                        }
                    } else {
                        all_resolved = false;
                        break;
                    }
                }
            }
            if all_resolved {
                out_syls.join(" ")
            } else {
                String::new()
            }
        };

        if converted_code.is_empty() {
            continue;
        }
        // 万象中文 script_translator 仅接受合法汉语拼音音节，过滤纯英文或含非拼音音节的词条
        let has_unmapped_non_pinyin = converted_code.split_whitespace().any(|syl| {
            !has_pinyin_tone_mark(syl) && !tone_index.is_valid_toneless_pinyin(syl)
        });
        if has_unmapped_non_pinyin {
            continue;
        }

        if cols.len() >= 3 {
            let rest = cols[2..].join("\t");
            let _ = writeln!(writer, "{}\t{}\t{}", word, converted_code, rest);
        } else {
            let _ = writeln!(writer, "{}\t{}", word, converted_code);
        }
    }

    writer
        .flush()
        .map_err(|e| format!("刷新万象转换词库缓冲失败: {}", e))?;
    drop(writer);

    fs::rename(&tmp_path, dest_path)
        .map_err(|e| format!("保存万象转换词库 {} 失败: {}", dest_path.display(), e))?;

    Ok(true)
}

pub fn scan_custom_dicts(user_dir: &str) -> Vec<CustomDictItem> {
    let mut list = Vec::new();
    let u_path = Path::new(user_dir);
    if !u_path.exists() {
        return list;
    }

    // 读取当前 rime_ice.extended.dict.yaml 中已启用的 import_tables
    let mut mounted_names = std::collections::HashSet::new();
    let ext_path = u_path.join("rime_ice.extended.dict.yaml");
    if ext_path.exists() {
        if let Ok(content) = fs::read_to_string(&ext_path) {
            let mut in_import = false;
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed == "import_tables:" {
                    in_import = true;
                    continue;
                }
                if in_import {
                    if (!trimmed.starts_with('-') && !trimmed.starts_with('#') && trimmed.contains(':')) || trimmed == "..." {
                        break;
                    }
                    if let Some((is_enabled, table_name, _)) = parse_import_table_line(line) {
                        if is_enabled {
                            mounted_names.insert(table_name);
                        }
                    }
                }
            }
        }
    } else {
        // 如果 extended 暂未生成，扫描主词典 rime_ice.dict.yaml 中的启用挂载项
        let main_dict = u_path.join("rime_ice.dict.yaml");
        if main_dict.exists() {
            if let Ok(content) = fs::read_to_string(&main_dict) {
                let mut in_import = false;
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed == "import_tables:" {
                        in_import = true;
                        continue;
                    }
                    if in_import {
                        if (!trimmed.starts_with('-') && !trimmed.starts_with('#') && trimmed.contains(':')) || trimmed == "..." {
                            break;
                        }
                        if let Some((is_enabled, table_name, _)) = parse_import_table_line(line) {
                            if is_enabled {
                                mounted_names.insert(table_name);
                            }
                        }
                    }
                }
            }
        }
    }

    // 同时读取本地实际存在的万象方案 *.custom.yaml 中的 translator/packs 挂载列表
    for wx_id in &["wanxiang", "wanxiang_pinyin", "wanxiang_t9", "wanxiang_t9i", "wanxiang_lite", "wanxiang_pro", "wanxiang_pure"] {
        let wx_schema = u_path.join(format!("{}.schema.yaml", wx_id));
        let wx_custom = u_path.join(format!("{}.custom.yaml", wx_id));
        if wx_schema.exists() && wx_custom.exists() {
            if let Ok(content) = fs::read_to_string(&wx_custom) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                    if let Some(packs) = val
                        .get("patch")
                        .and_then(|p| p.get("translator/packs"))
                        .and_then(|v| v.as_sequence())
                    {
                        for p in packs {
                            if let Some(s) = p.as_str() {
                                mounted_names.insert(s.to_string());
                                if let Some(stem) = s.strip_prefix("wx_pack_") {
                                    mounted_names.insert(format!("custom_dicts/{}", stem));
                                    mounted_names.insert(stem.to_string());
                                } else if let Some(stem) = s.strip_prefix("custom_dicts/wanxiang/") {
                                    mounted_names.insert(format!("custom_dicts/{}", stem));
                                    mounted_names.insert(stem.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 1. 扫描 custom_dicts/ 目录
    let custom_dir = u_path.join("custom_dicts");
    if custom_dir.exists() {
        if let Ok(entries) = fs::read_dir(&custom_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let fname = path.file_name().and_then(|f| f.to_str()).unwrap_or_default();
                    if fname.ends_with(".dict.yaml") {
                        let stem = fname.trim_end_matches(".dict.yaml");
                        let dict_name = format!("custom_dicts/{}", stem);
                        let meta = entry.metadata().ok();
                        let size_kb = meta.map(|m| (m.len() as f64) / 1024.0).unwrap_or(0.0);
                        let enabled = mounted_names.contains(&dict_name) || mounted_names.contains(stem);

                        list.push(CustomDictItem {
                            name: dict_name,
                            file_name: fname.to_string(),
                            full_path: path.to_string_lossy().to_string(),
                            description: format!("自定义扩展词典 ({})", fname),
                            enabled,
                            size_kb: (size_kb * 10.0).round() / 10.0,
                        });
                    }
                }
            }
        }
    }

    // 2. 扫描根目录下符合自定义命名的词典 (如以 custom_ 或 user_ 或 my_ 开头)
    if let Ok(entries) = fs::read_dir(u_path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let fname = path.file_name().and_then(|f| f.to_str()).unwrap_or_default();
                if fname.ends_with(".dict.yaml")
                    && fname != "rime_ice.dict.yaml"
                    && fname != "rime_ice.extended.dict.yaml"
                    && fname != "custom_phrase.dict.yaml"
                    && !fname.starts_with("wx_pack_")
                    && !fname.ends_with(".extended.dict.yaml")
                    && (fname.starts_with("custom") || fname.starts_with("user") || fname.starts_with("my") || mounted_names.contains(fname.trim_end_matches(".dict.yaml")))
                {
                    let stem = fname.trim_end_matches(".dict.yaml");
                    let meta = entry.metadata().ok();
                    let size_kb = meta.map(|m| (m.len() as f64) / 1024.0).unwrap_or(0.0);
                    let enabled = mounted_names.contains(stem);

                    if !list.iter().any(|d| d.file_name == fname) {
                        list.push(CustomDictItem {
                            name: stem.to_string(),
                            file_name: fname.to_string(),
                            full_path: path.to_string_lossy().to_string(),
                            description: format!("自定义扩展词典 ({})", fname),
                            enabled,
                            size_kb: (size_kb * 10.0).round() / 10.0,
                        });
                    }
                }
            }
        }
    }

    list
}

pub fn detect_schema_dict_mounts(user_dir: &str, schema_id: &str) -> SchemaDictMountsInfo {
    let u_path = Path::new(user_dir);
    let s_id = schema_id.trim();

    // 1. 获取方案显示名与主词典名
    let mut schema_name = s_id.to_string();
    let mut primary_dict_name = s_id.to_string();

    let mut schema_file = u_path.join(format!("{}.schema.yaml", s_id));
    if !schema_file.exists() {
        let mut candidate_schema_paths = vec![
            u_path.join("build").join(format!("{}.schema.yaml", s_id)),
            u_path.join("custom").join(format!("{}.schema.yaml", s_id)),
        ];
        #[cfg(target_os = "linux")]
        {
            for dir in &["/usr/share/rime-data", "/usr/local/share/rime-data", "/usr/share/rime"] {
                candidate_schema_paths.push(Path::new(dir).join(format!("{}.schema.yaml", s_id)));
            }
        }
        #[cfg(target_os = "macos")]
        {
            candidate_schema_paths.push(Path::new("/Library/Input Methods/Squirrel.app/Contents/SharedSupport").join(format!("{}.schema.yaml", s_id)));
        }
        let (detected_root, _, _) = crate::detector::detect_weasel_paths();
        if let Some(ref wr) = detected_root {
            candidate_schema_paths.push(Path::new(wr).join("data").join(format!("{}.schema.yaml", s_id)));
        }
        for csp in candidate_schema_paths {
            if csp.exists() {
                schema_file = csp;
                break;
            }
        }
    }

    if schema_file.exists() {
        if let Ok(content) = fs::read_to_string(&schema_file) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                if let Some(n) = val.get("schema").and_then(|s| s.get("name")).and_then(|v| v.as_str()) {
                    schema_name = n.to_string();
                }
                if let Some(d) = val.get("translator").and_then(|t| t.get("dictionary")).and_then(|v| v.as_str()) {
                    primary_dict_name = d.trim().to_string();
                }
            }
        }
    } else {
        // 根据常见 scheme_id 规范名称
        match s_id {
            "rime_ice" => { schema_name = "雾凇拼音".to_string(); primary_dict_name = "rime_ice".to_string(); }
            "rime_mint" | "rime_mint_simp" => { schema_name = "薄荷拼音".to_string(); primary_dict_name = "rime_mint".to_string(); }
            "rime_frost" | "frost_pinyin" => { schema_name = "白霜拼音".to_string(); primary_dict_name = "rime_frost".to_string(); }
            "wanxiang" | "wanxiang_pinyin" => { schema_name = "万象拼音".to_string(); primary_dict_name = "wanxiang".to_string(); }
            _ => {}
        }
    }

    // 2. 定位主词库入口文件
    let candidates = [
        format!("{}.dict.yaml", primary_dict_name),
        format!("{}.dict.yaml", s_id),
        format!("dicts/{}.dict.yaml", primary_dict_name),
        format!("dicts/{}.extended.dict.yaml", primary_dict_name),
        format!("{}.extended.dict.yaml", primary_dict_name),
        format!("{}.dict.yaml", s_id.replace("_simp", "")),
        format!("{}.dict.yaml", primary_dict_name.replace("_simp", "")),
    ];

    let mut found_dict_rel = String::new();
    let mut found_dict_path = PathBuf::new();

    for c in &candidates {
        let p = u_path.join(c);
        if p.exists() {
            found_dict_rel = c.clone();
            found_dict_path = p;
            break;
        }
    }

    // 如果还没有找到，做前缀模糊匹配
    if found_dict_rel.is_empty() {
        if let Ok(entries) = fs::read_dir(u_path) {
            for entry in entries.flatten() {
                let fname = entry.file_name().to_string_lossy().to_string();
                if fname.ends_with(".dict.yaml") && (fname.starts_with(s_id) || fname.starts_with(&primary_dict_name)) {
                    found_dict_rel = fname;
                    found_dict_path = entry.path();
                    break;
                }
            }
        }
    }

    // 如果在用户目录中仍未找到，查找系统共享目录与方案支持库
    if found_dict_rel.is_empty() {
        let mut shared_dirs: Vec<PathBuf> = Vec::new();
        #[cfg(target_os = "linux")]
        {
            for d in &["/usr/share/rime-data", "/usr/local/share/rime-data", "/usr/share/rime"] {
                shared_dirs.push(PathBuf::from(d));
            }
        }
        #[cfg(target_os = "macos")]
        {
            shared_dirs.push(PathBuf::from("/Library/Input Methods/Squirrel.app/Contents/SharedSupport"));
        }
        let (detected_root, _, _) = crate::detector::detect_weasel_paths();
        if let Some(ref wr) = detected_root {
            shared_dirs.push(PathBuf::from(wr).join("data"));
        }
        for sd in shared_dirs {
            for c in &candidates {
                let p = sd.join(c);
                if p.exists() {
                    found_dict_rel = c.clone();
                    found_dict_path = p;
                    break;
                }
            }
            if !found_dict_rel.is_empty() {
                break;
            }
        }
    }

    // 如果仍未找到，fallback 到默认预期
    if found_dict_rel.is_empty() {
        found_dict_rel = format!("{}.dict.yaml", primary_dict_name);
        found_dict_path = u_path.join(&found_dict_rel);
    }

    let is_ice_extended_managed = s_id == "rime_ice" || primary_dict_name == "rime_ice" || primary_dict_name == "rime_ice.extended";

    // 3. 构建已知词典说明字典
    let known_descs: std::collections::HashMap<&str, &str> = [
        // 薄荷拼音
        ("dicts/custom_simple", "薄荷用户常用自定义轻量词库（词条、符号与短语）"),
        ("dicts/rime_mint.chars", "单字词库（基础汉字规范全字表）"),
        ("dicts/rime_mint.base", "核心汉语基础常用字词库（高频现代词）"),
        ("dicts/rime_mint.correlation", "现代汉语上下文关联与习惯搭配词库"),
        ("dicts/rime_mint.compatible", "兼容性词表与异形词容错词库"),
        ("dicts/rime_mint.places", "中国与世界重点地理地名词库"),
        ("dicts/rime_mint.ext", "薄荷联想词库与网络流行词扩展库"),
        ("dicts/other_kaomoji", "颜文字表情专库（按双大写 VV 呼出）"),
        ("dicts/rime_ice.others", "雾凇补充词库与自动纠错支持"),
        ("dicts/rime_mint_word", "薄荷专有特色词汇与专有名词"),
        ("dicts/luna_pinyin.bopomofo", "薄荷注音与全拼兼容词库"),
        ("dicts/terra_pinyin.bopomofo", "地球拼音注音词库"),
        // 万象拼音
        ("dicts/zi", "万象带声调核心汉字全字表"),
        ("dicts/jichu", "万象核心基础词库（2~4字现代汉语常用词汇）"),
        ("dicts/lianxiang", "万象联想长词库（5字以上长词熟语与连打）"),
        ("dicts/cuoyin", "错音错字容错与超级注释提示词库"),
        ("dicts/duoyin", "多音字与多语境发音兼容词库"),
        ("dicts/shici", "中国经典唐诗宋词与文言名句词库"),
        ("dicts/diming", "全国行政区划与世界地理地名词库"),
        ("dicts/yixue", "现代医学医药专业术语词库"),
        ("dicts/huaxue", "现代化学化工专业术语词库"),
        ("dicts/yaopin", "常用临床药品与处方药物名称词库"),
        ("dicts/mingren", "历史与现代重要人物姓名库"),
        ("dicts/yiren", "文化演艺界知名公众人物词库"),
        ("dicts/wuzhong", "自然生物与动植物物种多样性专库"),
        ("dicts/renming", "高频现代百家姓中文人名词库"),
        ("dicts/taifeng", "气象气象台最新台风命名专库"),
        ("dicts/fangyan", "中国各大地域方言词汇精选库"),
        ("wanxiang_traditional", "万象繁体专用词典"),
        ("wanxiang_chengyu", "万象四字成语典故与经史典籍词库"),
        ("wanxiang_idiom", "万象俗语、俗话与名言名句库"),
        ("wanxiang_poetry", "万象历代经典古诗词文言名句词库"),
        ("wanxiang_wubi", "万象五笔字根拆字与辅助反查词库"),
        ("wanxiang_chaifen", "万象汉字部件拆解拼音词库"),
        // 雾凇拼音 / 白霜拼音
        ("cn_dicts/8105", "通用规范汉字表常用字 (8105 字)"),
        ("cn_dicts/41448", "大字表超大字符集全字表 (41448 字，生僻字)"),
        ("cn_dicts/GB18030-2022", "强制性国家标准 GB18030-2022 规范字表"),
        ("cn_dicts/base", "核心汉语基础词库（高频现代词）"),
        ("cn_dicts/ext", "扩展词库（网络流行词、成语、术语）"),
        ("cn_dicts/tencent", "腾讯词向量扩展词库（海量长词）"),
        ("cn_dicts/others", "诗词、文言文及补充杂项词库"),
        ("cn_dicts/corrections", "错音错字容错与纠错提示词库"),
        ("en_dicts/en", "英文核心基础词库"),
        ("en_dicts/en_ext", "英文扩展词汇词库"),
        ("dicts/8105", "白霜通用规范汉字表 (8105 字)"),
        ("dicts/41448", "白霜超大生僻字全字表 (41448 字)"),
        ("dicts/base", "白霜基础词库（现代汉语常用词汇）"),
        ("dicts/ext", "白霜扩展词库（网络新词、科技流行语）"),
        ("dicts/tencent", "白霜腾讯词向量高频词库"),
        ("dicts/chengyu", "白霜四字成语与经典典故词库"),
        ("dicts/idiom", "白霜熟语、俗语、惯用语句库"),
        ("dicts/poetry", "白霜历代诗词名篇精选名句库"),
        ("dicts/others", "白霜诗词文言文与杂项词汇"),
    ].into_iter().collect();

    // 4. 解析主词库中的挂载项
    let mut mounted_tables = Vec::new();
    if found_dict_path.exists() {
        if let Ok(content) = fs::read_to_string(&found_dict_path) {
            let mut in_import_tables = false;
            let mut seen_tables = std::collections::HashSet::new();

            for raw_line in content.lines() {
                let trimmed = raw_line.trim();

                if trimmed == "import_tables:" {
                    in_import_tables = true;
                    continue;
                }

                if in_import_tables {
                    // 如果遇到了顶层其他键或 YAML 结束标记，停止
                    if (!trimmed.starts_with('-') && !trimmed.starts_with('#') && trimmed.contains(':')) || trimmed == "..." {
                        break;
                    }

                    let (is_enabled, table_name, inline_comment) = match parse_import_table_line(raw_line) {
                        Some(v) => v,
                        None => continue,
                    };

                    if seen_tables.contains(&table_name) {
                        continue;
                    }
                    seen_tables.insert(table_name.clone());

                    // 检查物理文件是否存在与计算大小
                    let mut file_exists = false;
                    let mut file_size_kb = 0.0;
                    let mut rel_file_path = String::new();

                    let test_exts = [".dict.yaml", ".yaml", ".txt", ""];
                    for ext in test_exts {
                        let candidate_path = u_path.join(format!("{}{}", table_name, ext));
                        if candidate_path.exists() {
                            file_exists = true;
                            rel_file_path = format!("{}{}", table_name, ext);
                            if let Ok(meta) = candidate_path.metadata() {
                                file_size_kb = ((meta.len() as f64) / 1024.0 * 10.0).round() / 10.0;
                            }
                            break;
                        }
                    }

                    // 如果既不存在，又处于注释未启用状态，且为模板示例占位符（如 mydict1, mydict2 等），予以过滤
                    if !file_exists && !is_enabled && (table_name.contains("mydict") || table_name.contains("example") || inline_comment.contains("示例") || inline_comment.contains("挂载配置目录")) {
                        continue;
                    }

                    if rel_file_path.is_empty() {
                        rel_file_path = format!("{}.dict.yaml", table_name);
                    }

                    // 匹配说明：优先内置说明，其次行内注释，再次路径推导
                    let desc = if let Some(d) = known_descs.get(table_name.as_str()) {
                        d.to_string()
                    } else if !inline_comment.is_empty() {
                        inline_comment.to_string()
                    } else if table_name.starts_with("cn_dicts_cell/") {
                        format!("专业分类搜狗细胞词库 ({})", table_name.trim_start_matches("cn_dicts_cell/"))
                    } else {
                        format!("方案挂载词典 ({})", table_name)
                    };

                    mounted_tables.push(SchemaDictMountItem {
                        name: table_name,
                        relative_path: rel_file_path,
                        description: desc,
                        enabled: is_enabled,
                        exists: file_exists,
                        size_kb: file_size_kb,
                    });
                }
            }
        }
    }

    let primary_dict_exists = found_dict_path.exists();

    SchemaDictMountsInfo {
        schema_id: s_id.to_string(),
        schema_name,
        primary_dict_file: found_dict_rel,
        primary_dict_path: found_dict_path.to_string_lossy().to_string(),
        primary_dict_exists,
        mounted_tables,
        is_ice_extended_managed,
    }
}

pub fn toggle_table_in_file(dict_path: &Path, table_name: &str, enable: bool) -> Result<bool, String> {
    if !dict_path.exists() {
        return Ok(false);
    }

    let content = fs::read_to_string(dict_path).map_err(|e| format!("读取词库文件失败: {}", e))?;
    let mut new_lines = Vec::new();
    let mut in_import_tables = false;
    let mut modified = false;
    let mut found = false;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed == "import_tables:" {
            in_import_tables = true;
            new_lines.push(line.to_string());
            continue;
        }

        if in_import_tables {
            if (!trimmed.starts_with('-') && !trimmed.starts_with('#') && trimmed.contains(':')) || trimmed == "..." {
                if enable && !found {
                    new_lines.push(format!("  - {}", table_name));
                    modified = true;
                    found = true;
                }
                in_import_tables = false;
                new_lines.push(line.to_string());
                continue;
            }

            if let Some((_, parsed_name, comment)) = parse_import_table_line(line) {
                if parsed_name == table_name {
                    if found {
                        // 已经处理过同名表，过滤掉重复行（自动自愈排重）
                        modified = true;
                        continue;
                    }
                    found = true;

                    let new_line = if enable {
                        if comment.is_empty() {
                            format!("  - {}", table_name)
                        } else {
                            let pad = if table_name.len() < 18 { 18 - table_name.len() } else { 1 };
                            format!("  - {}{} # {}", table_name, " ".repeat(pad), comment)
                        }
                    } else {
                        if comment.is_empty() {
                            format!("  # - {}", table_name)
                        } else {
                            let pad = if table_name.len() < 16 { 16 - table_name.len() } else { 1 };
                            format!("  # - {}{} # {}", table_name, " ".repeat(pad), comment)
                        }
                    };

                    if line != new_line {
                        modified = true;
                    }
                    new_lines.push(new_line);
                    continue;
                }
            }
        }

        new_lines.push(line.to_string());
    }

    if enable && in_import_tables && !found {
        new_lines.push(format!("  - {}", table_name));
        modified = true;
    }

    if modified {
        fs::write(dict_path, new_lines.join("\n") + "\n").map_err(|e| format!("写入词库文件失败: {}", e))?;
    }

    Ok(modified)
}

pub fn detect_dict_mount_states(u_path: &Path, schema_id: &str, toggles: &mut RimeIceToggles) {
    let ext_dict_files = [
        u_path.join(format!("{}.extended.dict.yaml", schema_id)),
        u_path.join("rime_ice.extended.dict.yaml"),
    ];

    let mut parsed = false;

    for ext_path in &ext_dict_files {
        if ext_path.exists() {
            if let Ok(c) = fs::read_to_string(ext_path) {
                let mut in_import = false;
                let mut has_import_section = false;
                let mut lc = false;
                let mut base = false;
                let mut ext = false;
                let mut tencent = false;
                let mut others = false;

                for line in c.lines() {
                    let trimmed = line.trim();
                    if trimmed == "import_tables:" {
                        in_import = true;
                        continue;
                    }
                    if in_import {
                        if (!trimmed.starts_with('-') && !trimmed.starts_with('#') && trimmed.contains(':')) || trimmed == "..." {
                            break;
                        }
                        if let Some((is_enabled, tbl, _)) = parse_import_table_line(line) {
                            has_import_section = true;
                            if is_enabled {
                                if tbl.contains("41448") { lc = true; }
                                if tbl.ends_with("base") || tbl.contains("/base") { base = true; }
                                if tbl.ends_with("ext") || tbl.contains("/ext") { ext = true; }
                                if tbl.contains("tencent") { tencent = true; }
                                if tbl.ends_with("others") || tbl.contains("/others") { others = true; }
                            }
                        }
                    }
                }

                if has_import_section {
                    toggles.dict_large_char = lc;
                    toggles.dict_base = base;
                    toggles.dict_ext = ext;
                    toggles.dict_tencent = tencent;
                    toggles.dict_others = others;
                    parsed = true;
                    break;
                }
            }
        }
    }

    if !parsed {
        let main_dict_files = [
            u_path.join(format!("{}.dict.yaml", schema_id)),
            u_path.join("rime_ice.dict.yaml"),
        ];

        for main_path in &main_dict_files {
            if main_path.exists() {
                if let Ok(c) = fs::read_to_string(main_path) {
                    let mut in_import = false;
                    let mut has_import_section = false;
                    let mut lc = false;
                    let mut base = false;
                    let mut ext = false;
                    let mut tencent = false;
                    let mut others = false;

                    for line in c.lines() {
                        let trimmed = line.trim();
                        if trimmed == "import_tables:" {
                            in_import = true;
                            continue;
                        }
                        if in_import {
                            if (!trimmed.starts_with('-') && !trimmed.starts_with('#') && trimmed.contains(':')) || trimmed == "..." {
                                break;
                            }
                            if let Some((is_enabled, tbl, _)) = parse_import_table_line(line) {
                                has_import_section = true;
                                if is_enabled {
                                    if tbl.contains("41448") { lc = true; }
                                    if tbl.ends_with("base") || tbl.contains("/base") { base = true; }
                                    if tbl.ends_with("ext") || tbl.contains("/ext") { ext = true; }
                                    if tbl.contains("tencent") { tencent = true; }
                                    if tbl.ends_with("others") || tbl.contains("/others") { others = true; }
                                }
                            }
                        }
                    }

                    if has_import_section {
                        toggles.dict_large_char = lc;
                        toggles.dict_base = base;
                        toggles.dict_ext = ext;
                        toggles.dict_tencent = tencent;
                        toggles.dict_others = others;
                        break;
                    }
                }
            }
        }
    }
}

pub fn toggle_dict_mount_table(user_dir: &str, schema_id: &str, table_name: &str, enable: bool) -> Result<SchemaDictMountsInfo, String> {
    let u_path = Path::new(user_dir);
    let mounts_info = detect_schema_dict_mounts(user_dir, schema_id);
    let primary_dict = Path::new(&mounts_info.primary_dict_path);

    if !primary_dict.exists() {
        return Err(format!("主词库文件不存在: {}", mounts_info.primary_dict_file));
    }

    let _ = toggle_table_in_file(primary_dict, table_name, enable)?;

    if schema_id == "rime_ice" || mounts_info.is_ice_extended_managed {
        let ext_dict = u_path.join("rime_ice.extended.dict.yaml");
        if ext_dict.exists() && ext_dict != primary_dict {
            let _ = toggle_table_in_file(&ext_dict, table_name, enable);
        }
        let ice_dict = u_path.join("rime_ice.dict.yaml");
        if ice_dict.exists() && ice_dict != primary_dict {
            let _ = toggle_table_in_file(&ice_dict, table_name, enable);
        }
    }

    // 删除 build 目录下对应的 table.bin / reverse.bin，确保下次部署必定触发重新全量编译词典
    let build_dir = u_path.join("build");
    let dict_stem = primary_dict.file_stem().and_then(|s| s.to_str()).unwrap_or("").trim_end_matches(".dict");
    if !dict_stem.is_empty() {
        let _ = fs::remove_file(build_dir.join(format!("{}.table.bin", dict_stem)));
        let _ = fs::remove_file(build_dir.join(format!("{}.reverse.bin", dict_stem)));
    }
    let _ = fs::remove_file(build_dir.join("rime_ice.table.bin"));
    let _ = fs::remove_file(build_dir.join("rime_ice.reverse.bin"));
    let _ = fs::remove_file(build_dir.join("rime_ice.extended.table.bin"));
    let _ = fs::remove_file(build_dir.join("rime_ice.extended.reverse.bin"));

    Ok(detect_schema_dict_mounts(user_dir, schema_id))
}

fn decode_hex_utf8(hex: &str) -> Option<String> {
    let clean = hex.trim();
    if clean.is_empty() || clean.len() % 2 != 0 {
        return None;
    }
    let mut bytes = Vec::with_capacity(clean.len() / 2);
    for i in (0..clean.len()).step_by(2) {
        let b = u8::from_str_radix(&clean[i..i + 2], 16).ok()?;
        bytes.push(b);
    }
    String::from_utf8(bytes).ok()
}

pub fn import_dict_file_dialog(user_dir: &str) -> Result<Option<CustomDictItem>, String> {
    #[allow(unused_assignments)]
    let mut selected_path_str = String::new();

    #[cfg(target_os = "windows")]
    {
        let script = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$dialog = New-Object System.Windows.Forms.OpenFileDialog
$dialog.Title = '请选择要导入的 Rime 词库文件 (.dict.yaml 或 .txt)'
$dialog.Filter = 'Rime 词库文件 (*.dict.yaml;*.txt)|*.dict.yaml;*.txt|所有文件 (*.*)|*.*'
$dialog.Multiselect = $false
$form = New-Object System.Windows.Forms.Form
$form.TopMost = $true
if ($dialog.ShowDialog($form) -eq [System.Windows.Forms.DialogResult]::OK) {
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($dialog.FileName)
    Write-Output ([System.BitConverter]::ToString($bytes) -replace '-','')
}
"#;

        let mut cmd = std::process::Command::new("powershell");
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW: 隐藏黑窗口
        let output = cmd
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-STA", "-Command", script])
            .output()
            .map_err(|e| format!("启动文件选择器失败: {}", e))?;

        let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if raw.is_empty() {
            return Ok(None);
        }

        selected_path_str = decode_hex_utf8(&raw).unwrap_or(raw);
    }

    #[cfg(target_os = "macos")]
    {
        let script = "POSIX path of (choose file of type {\"yaml\", \"txt\"} with prompt \"请选择要导入的 Rime 词库文件 (.dict.yaml 或 .txt)\")";
        let output = std::process::Command::new("osascript")
            .args(["-e", script])
            .output()
            .map_err(|e| format!("启动文件选择器失败: {}", e))?;

        let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if raw.is_empty() {
            return Ok(None);
        }
        selected_path_str = raw;
    }

    #[cfg(target_os = "linux")]
    {
        // 优先使用原生 GTK 对话框（显式设置 set_keep_above(True)、set_modal(True) 与 present() 强行置顶激活）
        let py_script = r#"
import sys
try:
    import gi
    gi.require_version('Gtk', '3.0')
    from gi.repository import Gtk
    dialog = Gtk.FileChooserDialog(
        title='请选择要导入的 Rime 词库文件',
        action=Gtk.FileChooserAction.OPEN
    )
    dialog.add_buttons(
        Gtk.STOCK_CANCEL, Gtk.ResponseType.CANCEL,
        Gtk.STOCK_OPEN, Gtk.ResponseType.OK
    )
    dialog.set_keep_above(True)
    dialog.set_modal(True)
    dialog.set_position(Gtk.WindowPosition.CENTER)

    filter_dict = Gtk.FileFilter()
    filter_dict.set_name('Rime 词库文件 (*.dict.yaml, *.txt)')
    filter_dict.add_pattern('*.dict.yaml')
    filter_dict.add_pattern('*.txt')
    dialog.add_filter(filter_dict)

    filter_all = Gtk.FileFilter()
    filter_all.set_name('所有文件 (*.*)')
    filter_all.add_pattern('*')
    dialog.add_filter(filter_all)

    dialog.present()
    res = dialog.run()
    if res == Gtk.ResponseType.OK:
        print(dialog.get_filename())
    dialog.destroy()
except Exception:
    sys.exit(1)
"#;
        let mut got_file = false;
        if let Ok(py_out) = std::process::Command::new("python3").args(["-c", py_script]).output() {
            if py_out.status.success() {
                let raw = String::from_utf8_lossy(&py_out.stdout).trim().to_string();
                if !raw.is_empty() {
                    selected_path_str = raw;
                    got_file = true;
                }
            }
        }

        if !got_file && selected_path_str.is_empty() {
            let output = std::process::Command::new("zenity")
                .args(["--file-selection", "--modal", "--title=请选择要导入的 Rime 词库文件", "--file-filter=*.dict.yaml *.txt"])
                .output();

            if let Ok(o) = output {
                let raw = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if !raw.is_empty() {
                    selected_path_str = raw;
                }
            }
        }
    }

    if selected_path_str.is_empty() {
        return Ok(None);
    }

    let src_path = Path::new(&selected_path_str);
    if !src_path.exists() {
        return Err("所选文件不存在".to_string());
    }

    let content = fs::read_to_string(src_path)
        .map_err(|e| format!("读取词库文件失败 (请确保文件为 UTF-8 编码): {}", e))?;

    let file_stem = src_path.file_stem().and_then(|s| s.to_str()).unwrap_or("custom_dict");
    let clean_stem = file_stem.trim_end_matches(".dict").replace([' ', '-', '.'], "_");

    let u_path = Path::new(user_dir);
    let custom_dir = u_path.join("custom_dicts");
    if !custom_dir.exists() {
        let _ = fs::create_dir_all(&custom_dir);
    }

    let target_fname = format!("{}.dict.yaml", clean_stem);
    let target_path = custom_dir.join(&target_fname);

    let final_content = if content.contains("---") && content.contains("name:") {
        content
    } else {
        format!(
            "# Rime dictionary\n# encoding: utf-8\n---\nname: custom_dicts/{}\nversion: \"1.0\"\nsort: by_weight\nuse_preset_vocabulary: true\n...\n{}",
            clean_stem, content
        )
    };

    fs::write(&target_path, &final_content)
        .map_err(|e| format!("写入词库文件失败: {}", e))?;

    let dict_name = format!("custom_dicts/{}", clean_stem);
    let size_kb = (final_content.len() as f64) / 1024.0;

    Ok(Some(CustomDictItem {
        name: dict_name,
        file_name: target_fname,
        full_path: target_path.to_string_lossy().to_string(),
        description: format!("已导入的用户词库 ({})", clean_stem),
        enabled: true,
        size_kb: (size_kb * 10.0).round() / 10.0,
    }))
}

pub fn create_empty_dict(user_dir: &str, raw_name: &str) -> Result<CustomDictItem, String> {
    let clean_stem = raw_name.trim().trim_end_matches(".dict.yaml").trim_end_matches(".dict").replace([' ', '-', '.'], "_");
    if clean_stem.is_empty() {
        return Err("词库名称不能为空".to_string());
    }

    let u_path = Path::new(user_dir);
    let custom_dir = u_path.join("custom_dicts");
    if !custom_dir.exists() {
        let _ = fs::create_dir_all(&custom_dir);
    }

    let target_fname = format!("{}.dict.yaml", clean_stem);
    let target_path = custom_dir.join(&target_fname);

    if target_path.exists() {
        return Err(format!("词库文件 {} 已存在，请勿重复创建", target_fname));
    }

    let template = format!(
"# Rime dictionary
# encoding: utf-8
# 词典名称: {name}
# 格式规范: 词条<Tab>拼音编码<Tab>权重(可选)

---
name: custom_dicts/{name}
version: \"1.0\"
sort: by_weight
use_preset_vocabulary: true
...

# 在下方录入您的词条（注意：词条与编码之间请按键盘 Tab 键分隔）：
# 示例：
# 这是一个自定义词条\tzhe shi yi ge zi ding yi ci tiao\t100
",
        name = clean_stem
    );

    fs::write(&target_path, template)
        .map_err(|e| format!("创建词库文件失败: {}", e))?;

    let dict_name = format!("custom_dicts/{}", clean_stem);

    Ok(CustomDictItem {
        name: dict_name,
        file_name: target_fname,
        full_path: target_path.to_string_lossy().to_string(),
        description: format!("新建自定义词典 ({})", clean_stem),
        enabled: true,
        size_kb: 0.5,
    })
}

pub fn delete_custom_dict_file(user_dir: &str, file_name: &str) -> Result<(), String> {
    let u_path = Path::new(user_dir);
    let path1 = u_path.join("custom_dicts").join(file_name);
    let path2 = u_path.join(file_name);
    let stem = file_name.trim_end_matches(".dict.yaml");
    let wx_pack_root = u_path.join(format!("wx_pack_{}.dict.yaml", stem));
    let wx_cache_legacy = u_path.join("custom_dicts").join("wanxiang").join(file_name);

    if path1.exists() {
        fs::remove_file(path1).map_err(|e| format!("删除文件失败: {}", e))?;
    } else if path2.exists() {
        fs::remove_file(path2).map_err(|e| format!("删除文件失败: {}", e))?;
    } else {
        return Err("未找到指定词库文件".to_string());
    }
    if wx_pack_root.exists() {
        let _ = fs::remove_file(wx_pack_root);
    }
    if wx_cache_legacy.exists() {
        let _ = fs::remove_file(wx_cache_legacy);
    }
    Ok(())
}

pub fn detect_switch_reset(val: &serde_yaml::Value, switch_name: &str) -> Option<bool> {
    // 1. 如果是以结构化数组方式存在的 switches 列表 (如在 .schema.yaml 或全量定制中)
    let switches_node = val.get("switches").or_else(|| {
        val.get("patch").and_then(|p| p.get("switches"))
    });
    if let Some(switches) = switches_node.and_then(|s| s.as_sequence()) {
        for item in switches {
            if let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                if name == switch_name {
                    if let Some(r) = item.get("reset") {
                        if let Some(u) = r.as_u64() {
                            return Some(u != 0);
                        } else if let Some(i) = r.as_i64() {
                            return Some(i != 0);
                        } else if let Some(b) = r.as_bool() {
                            return Some(b);
                        }
                    }
                    // Rime 规范：声明了该开关但无明确 reset 时，默认初始状态为 0 (false)
                    return Some(false);
                }
            }
        }
    }

    // 2. 如果是以路径形式写在 patch 里的形式，如 switches/@name/emoji/reset
    if let Some(p) = val.get("patch").or(Some(val)) {
        let key_path = format!("switches/@name/{}/reset", switch_name);
        if let Some(v) = p.get(&key_path) {
            if let Some(u) = v.as_u64() {
                return Some(u != 0);
            } else if let Some(i) = v.as_i64() {
                return Some(i != 0);
            } else if let Some(b) = v.as_bool() {
                return Some(b);
            }
        }
        let obj_path = format!("switches/@name/{}", switch_name);
        if let Some(obj) = p.get(&obj_path) {
            if let Some(u) = obj.get("reset").and_then(|r| r.as_u64()) {
                return Some(u != 0);
            } else if let Some(i) = obj.get("reset").and_then(|r| r.as_i64()) {
                return Some(i != 0);
            } else if let Some(b) = obj.get("reset").and_then(|r| r.as_bool()) {
                return Some(b);
            }
        }

        if let Some(map) = p.as_mapping() {
            for (k, v) in map {
                if let Some(k_str) = k.as_str() {
                    if k_str.contains(switch_name) && k_str.ends_with("/reset") {
                        if let Some(u) = v.as_u64() {
                            return Some(u != 0);
                        } else if let Some(i) = v.as_i64() {
                            return Some(i != 0);
                        } else if let Some(b) = v.as_bool() {
                            return Some(b);
                        }
                    }
                }
            }
        }
    }

    // 3. 兜底文本包含检测
    let text = serde_yaml::to_string(val).unwrap_or_default();
    if text.contains(switch_name) {
        if text.contains(&format!("{}/reset: 1", switch_name))
            || text.contains(&format!("{}/reset: true", switch_name))
        {
            return Some(true);
        }
        if text.contains(&format!("{}/reset: 0", switch_name))
            || text.contains(&format!("{}/reset: false", switch_name))
        {
            return Some(false);
        }
    }

    None
}

#[derive(Clone, Debug)]
pub struct SwitchDetail {
    pub index: usize,
    pub actual_name: String,
    pub is_simplification_reversed: bool,
}

/// 跨平台多路径探测并查找指定方案的 schema.yaml 源文件
pub fn find_schema_file(user_dir: &str, schema_id: &str) -> Option<PathBuf> {
    let u_path = Path::new(user_dir);
    let mut candidate_paths = vec![
        u_path.join(format!("{}.schema.yaml", schema_id)),
        u_path.join("build").join(format!("{}.schema.yaml", schema_id)),
        u_path.join("custom").join(format!("{}.schema.yaml", schema_id)),
    ];

    let (detected_root, _, _) = crate::detector::detect_weasel_paths();
    if let Some(ref wr) = detected_root {
        candidate_paths.push(Path::new(wr).join("data").join(format!("{}.schema.yaml", schema_id)));
    }
    #[cfg(target_os = "linux")]
    {
        for dir in &["/usr/share/rime-data", "/usr/local/share/rime-data", "/usr/share/rime"] {
            candidate_paths.push(Path::new(dir).join(format!("{}.schema.yaml", schema_id)));
            candidate_paths.push(Path::new(dir).join("custom").join(format!("{}.schema.yaml", schema_id)));
        }
    }
    #[cfg(target_os = "macos")]
    {
        candidate_paths.push(Path::new("/Library/Input Methods/Squirrel.app/Contents/SharedSupport").join(format!("{}.schema.yaml", schema_id)));
    }

    for scheme_subdir in &[
        "scheme/rime-wanxiang-base/custom",
        "scheme/rime-wanxiang-base",
        "scheme/rime-frost-master",
        "scheme/oh-my-rime-main",
    ] {
        candidate_paths.push(Path::new(scheme_subdir).join(format!("{}.schema.yaml", schema_id)));
    }

    candidate_paths.into_iter().find(|cp| cp.exists())
}

/// 解析指定方案 schema 中的 switches 列表，找到与目标开关名称匹配的真实数字索引及极性信息
pub fn resolve_switch_detail_for_schema(user_dir: &str, schema_id: &str, switch_name: &str) -> Option<SwitchDetail> {
    if let Some(s_file) = find_schema_file(user_dir, schema_id) {
        if let Ok(c) = fs::read_to_string(&s_file) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(switches) = val.get("switches").and_then(|s| s.as_sequence()) {
                    for (idx, item) in switches.iter().enumerate() {
                        if let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                            if name == switch_name {
                                let is_reversed = switch_name == "traditionalization" && (name == "simplification" || name == "zh_simp");
                                return Some(SwitchDetail { index: idx, actual_name: name.to_string(), is_simplification_reversed: is_reversed });
                            }
                            if switch_name == "traditionalization" && (name == "transcription" || name == "traditionalize" || name == "zh_simp" || name == "simplification") {
                                let is_reversed = name == "simplification" || name == "zh_simp";
                                return Some(SwitchDetail { index: idx, actual_name: name.to_string(), is_simplification_reversed: is_reversed });
                            }
                            if switch_name == "emoji" && (name == "emoji_suggestion") {
                                return Some(SwitchDetail { index: idx, actual_name: name.to_string(), is_simplification_reversed: false });
                            }
                            if (switch_name == "chinese_english" || switch_name == "english_chinese")
                                && (name == "english_chinese" || name == "chinese_english")
                            {
                                return Some(SwitchDetail { index: idx, actual_name: name.to_string(), is_simplification_reversed: false });
                            }
                            if switch_name == "search_single_char" && (name == "char_priority") {
                                return Some(SwitchDetail { index: idx, actual_name: name.to_string(), is_simplification_reversed: false });
                            }
                        }
                        if let Some(options) = item.get("options").and_then(|o| o.as_sequence()) {
                            for opt in options {
                                if let Some(opt_str) = opt.as_str() {
                                    if opt_str == switch_name {
                                        let is_reversed = switch_name == "traditionalization" && (opt_str == "simplification" || opt_str == "zh_simp");
                                        return Some(SwitchDetail { index: idx, actual_name: opt_str.to_string(), is_simplification_reversed: is_reversed });
                                    }
                                    if switch_name == "traditionalization" && (opt_str == "s2t" || opt_str == "s2s" || opt_str == "zh_simp" || opt_str == "zh_trad") {
                                        let is_reversed = opt_str == "zh_simp" || opt_str == "simplification";
                                        return Some(SwitchDetail { index: idx, actual_name: opt_str.to_string(), is_simplification_reversed: is_reversed });
                                    }
                                    if switch_name == "tone_display" && opt_str == "tone_display" {
                                        return Some(SwitchDetail { index: idx, actual_name: opt_str.to_string(), is_simplification_reversed: false });
                                    }
                                    if (switch_name == "tone_hint" || switch_name == "spelling_hints") && (opt_str == "tone_hint" || opt_str == "comment_off" || opt_str == "toneless_hint") {
                                        return Some(SwitchDetail { index: idx, actual_name: opt_str.to_string(), is_simplification_reversed: false });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 内置主流方案已知标准索引 Fallback（精确针对各个子方案）
    let idx = match schema_id {
        "rime_ice" => match switch_name {
            "ascii_punct" => Some(1),
            "traditionalization" => Some(2),
            "emoji" => Some(3),
            "full_shape" => Some(4),
            "search_single_char" => Some(5),
            "dict_comment" => Some(6),
            _ => None,
        },
        "rime_mint" | "rime_mint_simp" | "rime_mint_flypy" | "rime_mint_mspy" | "mint_pinyin" | "mint_pinyin_simp" => match switch_name {
            "emoji" | "emoji_suggestion" => Some(1),
            "full_shape" => Some(2),
            "tone_display" => Some(3),
            "traditionalization" | "transcription" => Some(4),
            "ascii_punct" => Some(5),
            _ => None,
        },
        "rime_frost" | "frost_pinyin" | "frost" => match switch_name {
            "traditionalization" => Some(1),
            "full_shape" => Some(2),
            "ascii_punct" => Some(3),
            "emoji" => Some(4),
            "chinese_english" => Some(5),
            "mars" => Some(6),
            "chaifen" => Some(7),
            "pin_cand" => Some(8),
            _ => None,
        },
        "wanxiang_lite" | "wanxiang_pure" => match switch_name {
            "ascii_punct" => Some(1),
            "full_shape" => Some(2),
            "emoji" => Some(3),
            "chinese_english" | "english_chinese" => Some(4),
            "traditionalization" | "s2t" => Some(6),
            "abbrev" => Some(7),
            "tone_hint" | "spelling_hints" | "toneless_hint" => Some(8),
            "search_single_char" | "char_priority" => Some(9),
            _ => None,
        },
        "wanxiang_t9" | "wanxiang_t9i" => match switch_name {
            "ascii_punct" => Some(1),
            "full_shape" => Some(2),
            "emoji" => Some(3),
            "chinese_english" | "english_chinese" => Some(4),
            "charset_filter" => Some(5),
            "context_reorder" => Some(6),
            "tone_display" => Some(7),
            "traditionalization" | "s2t" => Some(8),
            "tone_hint" | "spelling_hints" | "comment_off" => Some(9),
            "super_tips" => Some(10),
            "search_single_char" | "char_priority" => Some(11),
            _ => None,
        },
        s if s.starts_with("wanxiang") => match switch_name {
            "ascii_punct" => Some(1),
            "full_shape" => Some(2),
            "emoji" => Some(3),
            "chinese_english" | "english_chinese" => Some(4),
            "context_reorder" => Some(5),
            "tone_display" => Some(6),
            "traditionalization" | "s2t" => Some(7),
            "abbrev" => Some(8),
            "tone_hint" | "spelling_hints" | "comment_off" => Some(9),
            "super_tips" => Some(10),
            "charset_filter" => Some(11),
            "search_single_char" | "char_priority" => Some(12),
            _ => None,
        },
        _ => None,
    };

    idx.map(|i| SwitchDetail {
        index: i,
        actual_name: switch_name.to_string(),
        is_simplification_reversed: false,
    })
}

/// 解析指定方案 schema 中的 switches 列表，找到与目标开关名称匹配的真实数字索引
pub fn resolve_switch_index_for_schema(user_dir: &str, schema_id: &str, switch_name: &str) -> Option<usize> {
    resolve_switch_detail_for_schema(user_dir, schema_id, switch_name).map(|d| d.index)
}

pub fn detect_user_predict_mode(
    val: &serde_yaml::Value,
    user_dir: &str,
    schema_id: &str,
) -> Option<String> {
    let idx = resolve_switch_index_for_schema(user_dir, schema_id, "user_predict_off")?;
    let key = format!("switches/@{}/reset", idx);
    let p = val.get("patch").or(Some(val))?;
    let v = p.get(&key)?;
    let num = v.as_u64().or_else(|| v.as_i64().map(|i| i.max(0) as u64))?;
    match num {
        0 => Some("off".to_string()),
        1 => Some("reorder".to_string()),
        2 => Some("post".to_string()),
        _ => None,
    }
}

pub fn detect_schema_switch_state(
    val: &serde_yaml::Value,
    user_dir: &str,
    schema_id: &str,
    switch_names: &[&str],
) -> Option<bool> {
    for name in switch_names {
        if let Some(b) = detect_switch_reset(val, name) {
            return Some(b);
        }
        if let Some(detail) = resolve_switch_detail_for_schema(user_dir, schema_id, name) {
            let key = format!("switches/@{}/reset", detail.index);
            if let Some(p) = val.get("patch").or(Some(val)) {
                if let Some(v) = p.get(&key) {
                    let num_val = if let Some(u) = v.as_u64() {
                        Some(u)
                    } else if let Some(i) = v.as_i64() {
                        Some(i as u64)
                    } else if let Some(b) = v.as_bool() {
                        Some(if b { 1 } else { 0 })
                    } else {
                        None
                    };

                    if let Some(u) = num_val {
                        if detail.is_simplification_reversed {
                            // 针对原生方案的 simplification/zh_simp 开关：1 为开启简化（输出简体），0 为关闭简化（输出繁体）
                            // 故 traditionalization 值为 true (繁体) 当且仅当 u == 0
                            return Some(u == 0);
                        }
                        if schema_id.starts_with("wanxiang") {
                            if switch_names.contains(&"tone_display") {
                                return Some(u == 1);
                            }
                            if switch_names.contains(&"traditionalization") || switch_names.contains(&"s2t") {
                                return Some(u == 1);
                            }
                            if switch_names.contains(&"tone_hint") || switch_names.contains(&"spelling_hints") {
                                return Some(u == 1 || u == 2);
                            }
                        }
                        return Some(u != 0);
                    }
                }
            }
        }
    }
    None
}

fn detect_spelling_hints_from_val(val: &serde_yaml::Value) -> Option<bool> {
    if let Some(patch) = val.get("patch").and_then(|p| p.as_mapping()) {
        if let Some(v) = patch.get(&serde_yaml::Value::String("translator/keep_comments".to_string())) {
            if let Some(b) = v.as_bool() {
                return Some(b);
            }
        }
        if let Some(v) = patch.get(&serde_yaml::Value::String("translator/spelling_hints".to_string())) {
            if let Some(u) = v.as_u64() {
                return Some(u > 0);
            } else if let Some(i) = v.as_i64() {
                return Some(i > 0);
            }
        }
        if let Some(trans) = patch.get(&serde_yaml::Value::String("translator".to_string())) {
            if let Some(b) = trans.get("keep_comments").and_then(|v| v.as_bool()) {
                return Some(b);
            }
            if let Some(u) = trans.get("spelling_hints").and_then(|v| v.as_u64()) {
                return Some(u > 0);
            } else if let Some(i) = trans.get("spelling_hints").and_then(|v| v.as_i64()) {
                return Some(i > 0);
            }
        }
    }
    if let Some(trans) = val.get("translator") {
        if let Some(b) = trans.get("keep_comments").and_then(|v| v.as_bool()) {
            return Some(b);
        }
        if let Some(u) = trans.get("spelling_hints").and_then(|v| v.as_u64()) {
            return Some(u > 0);
        } else if let Some(i) = trans.get("spelling_hints").and_then(|v| v.as_i64()) {
            return Some(i > 0);
        }
    }
    None
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SchemaStateConfig {
    pub schema_id: String,
    pub fuzzy_pinyin: FuzzyPinyinConfig,
    pub toggles: RimeIceToggles,
}

pub fn get_schema_toggles_and_fuzzy(user_dir: &str, schema_id: &str) -> SchemaStateConfig {
    let u_path = Path::new(user_dir);
    let mut fuzzy = FuzzyPinyinConfig::default();
    let mut toggles = RimeIceToggles::default();
    let mut has_custom_pin = false;

    let detect_any_switch = |val: &serde_yaml::Value, names: &[&str]| -> Option<bool> {
        for name in names {
            if let Some(b) = detect_switch_reset(val, name) {
                return Some(b);
            }
        }
        None
    };

    // 1. 读取基础 schema.yaml
    if let Some(s_file) = find_schema_file(user_dir, schema_id) {
        if let Ok(c) = fs::read_to_string(&s_file) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(b) = detect_any_switch(&val, &["traditionalization", "transcription", "s2t"]) {
                    toggles.traditionalization = b;
                }
                if let Some(b) = detect_switch_reset(&val, "full_shape") { toggles.full_shape = b; }
                if let Some(b) = detect_switch_reset(&val, "ascii_punct") { toggles.ascii_punct = b; }
                if let Some(b) = detect_any_switch(&val, &["search_single_char", "char_priority"]) {
                    toggles.search_single_char = b;
                }
                if let Some(b) = detect_any_switch(&val, &["emoji", "emoji_suggestion"]) {
                    toggles.emoji = b;
                }
                if !schema_id.starts_with("wanxiang") {
                    if let Some(b) = detect_spelling_hints_from_val(&val) {
                        toggles.spelling_hints = b;
                    }
                }
                if let Some(b) = detect_switch_reset(&val, "chinese_english") { toggles.chinese_english = b; }
                if let Some(b) = detect_switch_reset(&val, "mars") { toggles.mars = b; }
                if let Some(b) = detect_switch_reset(&val, "chaifen") { toggles.chaifen = b; }
                if let Some(b) = detect_switch_reset(&val, "pin_cand") { toggles.pin_cand = b; }
                if let Some(b) = detect_switch_reset(&val, "tone_display") { toggles.tone_display = b; }
                if let Some(b) = detect_switch_reset(&val, "super_tips") { toggles.super_tips = b; }
                if let Some(b) = detect_switch_reset(&val, "charset_filter") { toggles.charset_filter = b; }
                if let Some(b) = detect_switch_reset(&val, "abbrev") { toggles.abbrev = b; }
                if let Some(m) = detect_user_predict_mode(&val, user_dir, schema_id) { toggles.user_predict_mode = m; }
                if let Some(b) = detect_switch_reset(&val, "tone_hint") { toggles.spelling_hints = b; }
                if let Some(b) = detect_switch_reset(&val, "dict_comment") { toggles.dict_comment = b; }
                if let Some(lang) = val.get("grammar").and_then(|g| g.get("language")).and_then(|v| v.as_str()) {
                    let trimmed = lang.trim();
                    if !trimmed.is_empty() && trimmed != "~" && trimmed != "null" {
                        toggles.enable_grammar = true;
                        toggles.grammar_model = trimmed.to_string();
                        if let Some(max_l) = val.get("grammar").and_then(|g| g.get("collocation_max_length")).and_then(|v| v.as_u64()) {
                            toggles.grammar_collocation_max_length = max_l as u32;
                        }
                        if let Some(min_l) = val.get("grammar").and_then(|g| g.get("collocation_min_length")).and_then(|v| v.as_u64()) {
                            toggles.grammar_collocation_min_length = min_l as u32;
                        }
                    }
                }
                if let Some(dc) = val.get("dict_comment_filter") {
                    if let Some(b) = dc.get("enable_chinese_to_english").and_then(|v| v.as_bool()) {
                        toggles.dict_comment_chinese_to_english = b;
                    }
                    if let Some(b) = dc.get("enable_chinese_to_japanese").and_then(|v| v.as_bool()) {
                        toggles.dict_comment_chinese_to_japanese = b;
                    }
                    if let Some(b) = dc.get("enable_english_to_chinese").and_then(|v| v.as_bool()) {
                        toggles.dict_comment_english_to_chinese = b;
                    }
                    if let Some(u) = dc.get("max_defs").and_then(|v| v.as_u64()) {
                        toggles.dict_comment_max_defs = u as u32;
                    }
                    if let Some(u) = dc.get("max_length").and_then(|v| v.as_u64()) {
                        toggles.dict_comment_max_length = u as u32;
                    }
                    if toggles.dict_comment_chinese_to_english && toggles.dict_comment_chinese_to_japanese {
                        let use_ja = detect_switch_reset(&val, "dict_lang").unwrap_or(false);
                        toggles.dict_comment_chinese_to_japanese = use_ja;
                        toggles.dict_comment_chinese_to_english = !use_ja;
                    }
                } else if let Some(use_ja) = detect_switch_reset(&val, "dict_lang") {
                    if toggles.dict_comment_chinese_to_english {
                        toggles.dict_comment_chinese_to_japanese = use_ja;
                        toggles.dict_comment_chinese_to_english = !use_ja;
                    }
                }

                // 探测自带的拼音运算
                if let Some(algebra) = val.get("speller").and_then(|s| s.get("algebra")) {
                    let text = serde_yaml::to_string(algebra).unwrap_or_default();
                    if text.contains("derive/^([zcs])h/$1/") { fuzzy.z_zh = true; fuzzy.c_ch = true; fuzzy.s_sh = true; }
                    if text.contains("derive/^l/n/") { fuzzy.l_n = true; }
                    if text.contains("derive/^f/h/") { fuzzy.f_h = true; }
                    if text.contains("derive/^l/r/") { fuzzy.l_r = true; }
                    if text.contains("derive/an$/ang/") { fuzzy.an_ang = true; }
                    if text.contains("derive/en$/eng/") { fuzzy.en_eng = true; }
                    if text.contains("derive/in$/ing/") { fuzzy.in_ing = true; }
                    if text.contains("derive/ian$/iang/") { fuzzy.ian_iang = true; }
                    if text.contains("derive/uan$/uang/") { fuzzy.uan_uang = true; }
                    if text.contains("derive/ong$/on/") || text.contains("derive/uen$/un/") { fuzzy.common_typos = true; }
                }

                // 探测自带的 translators
                if let Some(translators) = val.get("engine").and_then(|e| e.get("translators")) {
                    let trans_text = serde_yaml::to_string(translators).unwrap_or_default();
                    toggles.enable_melt_eng = trans_text.contains("melt_eng");
                }

                detect_sorting_and_pin_from_val(&val, &mut toggles, &mut has_custom_pin, false);
            }
        }
    }

    // 2. 读取 user.yaml 中的运行时用户选项作为备用初值
    let user_yaml_path = u_path.join("user.yaml");
    if user_yaml_path.exists() {
        if let Ok(c) = fs::read_to_string(&user_yaml_path) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(opts) = val.get("var").and_then(|v| v.get("option")) {
                    if let Some(b) = opts.get("full_shape").and_then(|v| v.as_bool()) {
                        toggles.full_shape = b;
                    }
                    if let Some(b) = opts.get("ascii_punct").and_then(|v| v.as_bool()) {
                        toggles.ascii_punct = b;
                    }
                    if let Some(b) = opts.get("traditionalization").and_then(|v| v.as_bool()) {
                        toggles.traditionalization = b;
                    } else if let Some(b) = opts.get("zh_simp").or_else(|| opts.get("simplification")).and_then(|v| v.as_bool()) {
                        toggles.traditionalization = !b;
                    }
                    if let Some(b) = opts.get("emoji").and_then(|v| v.as_bool()) {
                        toggles.emoji = b;
                    }
                    if let Some(b) = opts.get("search_single_char").and_then(|v| v.as_bool()) {
                        toggles.search_single_char = b;
                    }
                    if let Some(b) = opts.get("dict_comment").and_then(|v| v.as_bool()) {
                        toggles.dict_comment = b;
                    }
                    if let Some(b) = opts.get("chinese_english").and_then(|v| v.as_bool()) {
                        toggles.chinese_english = b;
                    }
                }
            }
        }
    }

    // 3. 读取方案特定的 custom.yaml 补丁（高优先级覆盖，保证用户显式保存的补丁绝对生效）
    let custom_file = u_path.join(format!("{}.custom.yaml", schema_id));
    if custom_file.exists() {
        if let Ok(c) = fs::read_to_string(&custom_file) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["traditionalization", "transcription", "s2t"]) {
                    toggles.traditionalization = b;
                }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["full_shape"]) { toggles.full_shape = b; }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["ascii_punct"]) { toggles.ascii_punct = b; }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["search_single_char", "char_priority"]) {
                    toggles.search_single_char = b;
                }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["emoji", "emoji_suggestion"]) {
                    toggles.emoji = b;
                }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["chinese_english"]) { toggles.chinese_english = b; }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["mars"]) { toggles.mars = b; }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["chaifen"]) { toggles.chaifen = b; }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["pin_cand"]) { toggles.pin_cand = b; }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["tone_display"]) {
                    toggles.tone_display = b;
                    if schema_id.contains("mint") {
                        toggles.spelling_hints = b;
                    }
                }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["super_tips"]) { toggles.super_tips = b; }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["charset_filter"]) { toggles.charset_filter = b; }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["abbrev"]) { toggles.abbrev = b; }
                if let Some(m) = detect_user_predict_mode(&val, user_dir, schema_id) { toggles.user_predict_mode = m; }
                if !schema_id.starts_with("wanxiang") {
                    if let Some(b) = detect_spelling_hints_from_val(&val) { toggles.spelling_hints = b; }
                }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["tone_hint"]) {
                    toggles.spelling_hints = b;
                }
                if let Some(b) = detect_schema_switch_state(&val, user_dir, schema_id, &["dict_comment"]) {
                    toggles.dict_comment = b;
                }

                if let Some(patch) = val.get("patch") {
                    if schema_id.starts_with("wanxiang") {
                        read_wanxiang_engine_toggles_from_patch(patch, &mut toggles);
                    }
                    if let Some(dc) = patch.get("dict_comment_filter") {
                        if let Some(b) = dc.get("enable_chinese_to_english").and_then(|v| v.as_bool()) {
                            toggles.dict_comment_chinese_to_english = b;
                        }
                        if let Some(b) = dc.get("enable_chinese_to_japanese").and_then(|v| v.as_bool()) {
                            toggles.dict_comment_chinese_to_japanese = b;
                        }
                        if let Some(b) = dc.get("enable_english_to_chinese").and_then(|v| v.as_bool()) {
                            toggles.dict_comment_english_to_chinese = b;
                        }
                        if let Some(u) = dc.get("max_defs").and_then(|v| v.as_u64()) {
                            toggles.dict_comment_max_defs = u as u32;
                        }
                        if let Some(u) = dc.get("max_length").and_then(|v| v.as_u64()) {
                            toggles.dict_comment_max_length = u as u32;
                        }
                        if toggles.dict_comment_chinese_to_english && toggles.dict_comment_chinese_to_japanese {
                            let use_ja = detect_schema_switch_state(&val, user_dir, schema_id, &["dict_lang"]).unwrap_or(false);
                            toggles.dict_comment_chinese_to_japanese = use_ja;
                            toggles.dict_comment_chinese_to_english = !use_ja;
                        }
                    }

                    // 探测英文混输补全 (melt_eng)
                    if let Some(translators) = patch.get("engine/translators") {
                        let text = serde_yaml::to_string(translators).unwrap_or_default();
                        toggles.enable_melt_eng = text.contains("melt_eng");
                    }

                    // 探测部件拆字反查 (radical_pinyin)
                    if let Some(rad) = patch.get("recognizer/patterns/radical_lookup") {
                        if let Some(s) = rad.as_str() {
                            toggles.enable_radical_pinyin = !s.trim().is_empty();
                        } else if rad.is_null() {
                            toggles.enable_radical_pinyin = false;
                        }
                    }

                    if let Some(algebra) = patch.get("speller/algebra").or_else(|| patch.get("speller/algebra/+")) {
                        let text = serde_yaml::to_string(algebra).unwrap_or_default();
                        if text.contains("derive/^([zcs])h/$1/") { fuzzy.z_zh = true; fuzzy.c_ch = true; fuzzy.s_sh = true; }
                        if text.contains("derive/^l/n/") { fuzzy.l_n = true; }
                        if text.contains("derive/^f/h/") { fuzzy.f_h = true; }
                        if text.contains("derive/^l/r/") { fuzzy.l_r = true; }
                        if text.contains("derive/an$/ang/") { fuzzy.an_ang = true; }
                        if text.contains("derive/en$/eng/") { fuzzy.en_eng = true; }
                        if text.contains("derive/in$/ing/") { fuzzy.in_ing = true; }
                        if text.contains("derive/ian$/iang/") { fuzzy.ian_iang = true; }
                        if text.contains("derive/uan$/uang/") { fuzzy.uan_uang = true; }
                        if text.contains("derive/ong$/on/") || text.contains("derive/uen$/un/") { fuzzy.common_typos = true; }
                    }

                    let patch_text = serde_yaml::to_string(patch).unwrap_or_default();
                    if patch_text.contains("41448") {
                        toggles.dict_large_char = true;
                    }

                    // Octagram 语言模型探测 (方案特定 custom.yaml)
                    let lang_val = patch.get("grammar/language")
                        .or_else(|| patch.get("grammar").and_then(|g| g.get("language")));
                    if let Some(v) = lang_val {
                        if let Some(lang) = v.as_str() {
                            let trimmed = lang.trim();
                            if !trimmed.is_empty() && trimmed != "~" && trimmed != "null" {
                                toggles.enable_grammar = true;
                                toggles.grammar_model = trimmed.to_string();
                            } else {
                                toggles.enable_grammar = false;
                            }
                        } else if v.is_null() {
                            toggles.enable_grammar = false;
                        }
                    }
                    if let Some(max_l) = patch.get("grammar/collocation_max_length").and_then(|v| v.as_u64())
                        .or_else(|| patch.get("grammar").and_then(|g| g.get("collocation_max_length")).and_then(|v| v.as_u64()))
                    {
                        toggles.grammar_collocation_max_length = max_l as u32;
                    }
                    if let Some(min_l) = patch.get("grammar/collocation_min_length").and_then(|v| v.as_u64())
                        .or_else(|| patch.get("grammar").and_then(|g| g.get("collocation_min_length")).and_then(|v| v.as_u64()))
                    {
                        toggles.grammar_collocation_min_length = min_l as u32;
                    }

                    detect_sorting_and_pin_from_val(patch, &mut toggles, &mut has_custom_pin, true);
                }
            }
        }
    }

    // 4. 读取词典扩展清单与主词典中的子表勾选状态
    detect_dict_mount_states(&u_path, schema_id, &mut toggles);

    // 探测英文大小写派生规则 (melt_eng)
    let melt_custom = u_path.join("melt_eng.custom.yaml");
    if melt_custom.exists() {
        if let Ok(c) = fs::read_to_string(&melt_custom) {
            if c.contains("derive/^.+$/\\L$0/") || c.contains("derive/^.+$/\\L$0") || (c.contains("derive/^.+$/") && !c.contains("derive/^.{4,}$/")) {
                toggles.melt_eng_all_case = true;
            } else if c.contains("derive/^.{4,}$/") {
                toggles.melt_eng_all_case = false;
            }
        }
    } else {
        let melt_schema = u_path.join("melt_eng.schema.yaml");
        if melt_schema.exists() {
            if let Ok(c) = fs::read_to_string(&melt_schema) {
                if c.contains("derive/^.+$/\\L$0/") || c.contains("derive/^.+$/\\L$0") || (c.contains("derive/^.+$/") && !c.contains("derive/^.{4,}$/")) {
                    toggles.melt_eng_all_case = true;
                } else if c.contains("derive/^.{4,}$/") {
                    toggles.melt_eng_all_case = false;
                }
            }
        }
    }

    // 若未显式配置语言模型名称但目录下检测到了 .gram 模型，预填默认模型
    if toggles.grammar_model.is_empty() {
        let scanned_models = crate::detector::scan_grammar_models(&u_path);
        if let Some(first) = scanned_models.first() {
            toggles.grammar_model = first.name.clone();
        }
    }

    // 探测打字统计 (input_stats.lua) 是否已启用（必须补丁已挂载且 lua 文件存在）
    let lua_file = u_path.join("lua").join("input_stats.lua");
    let mut stats_patch_detected = false;
    let custom_file = u_path.join(format!("{}.custom.yaml", schema_id));
    if custom_file.exists() {
        if let Ok(c) = fs::read_to_string(&custom_file) {
            if c.contains("lua_filter@*input_stats") {
                stats_patch_detected = true;
            }
        }
    }
    toggles.enable_typing_stats = lua_file.exists() && stats_patch_detected;

    SchemaStateConfig {
        schema_id: schema_id.to_string(),
        fuzzy_pinyin: fuzzy,
        toggles,
    }
}

/// 维护 user.yaml 中的 var/option 字段及主输入方案激活状态，确保 librime 运行时状态与用户设置一致
pub fn update_user_yaml_options(user_dir: &str, toggles: &RimeIceToggles, primary_schema_id: Option<&str>) {
    let u_path = Path::new(user_dir);
    let user_yaml_path = u_path.join("user.yaml");
    let mut data: serde_yaml::Value = if user_yaml_path.exists() {
        fs::read_to_string(&user_yaml_path)
            .ok()
            .and_then(|c| serde_yaml::from_str(&c).ok())
            .unwrap_or_else(|| serde_yaml::Value::Mapping(serde_yaml::Mapping::new()))
    } else {
        serde_yaml::Value::Mapping(serde_yaml::Mapping::new())
    };

    if !data.is_mapping() {
        data = serde_yaml::Value::Mapping(serde_yaml::Mapping::new());
    }

    let map = data.as_mapping_mut().unwrap();
    let var_key = serde_yaml::Value::String("var".to_string());
    if !map.contains_key(&var_key) || !map[&var_key].is_mapping() {
        map.insert(var_key.clone(), serde_yaml::Value::Mapping(serde_yaml::Mapping::new()));
    }

    let var_map = map.get_mut(&var_key).unwrap().as_mapping_mut().unwrap();

    // 同步主输入方案激活状态至 user.yaml (previously_selected_schema 及访问时间戳)
    if let Some(schema_id) = primary_schema_id {
        let trimmed_id = schema_id.trim();
        if !trimmed_id.is_empty() {
            var_map.insert(
                serde_yaml::Value::String("previously_selected_schema".to_string()),
                serde_yaml::Value::String(trimmed_id.to_string()),
            );

            // 更新 schema_access_time
            let sat_key = serde_yaml::Value::String("schema_access_time".to_string());
            if !var_map.contains_key(&sat_key) || !var_map[&sat_key].is_mapping() {
                var_map.insert(sat_key.clone(), serde_yaml::Value::Mapping(serde_yaml::Mapping::new()));
            }
            if let Some(sat_map) = var_map.get_mut(&sat_key).and_then(|v| v.as_mapping_mut()) {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                sat_map.insert(
                    serde_yaml::Value::String(trimmed_id.to_string()),
                    serde_yaml::Value::Number(serde_yaml::Number::from(now)),
                );
            }
        }
    }

    let option_key = serde_yaml::Value::String("option".to_string());
    if !var_map.contains_key(&option_key) || !var_map[&option_key].is_mapping() {
        var_map.insert(option_key.clone(), serde_yaml::Value::Mapping(serde_yaml::Mapping::new()));
    }

    let opt_map = var_map.get_mut(&option_key).unwrap().as_mapping_mut().unwrap();
    opt_map.insert(
        serde_yaml::Value::String("full_shape".to_string()),
        serde_yaml::Value::Bool(toggles.full_shape),
    );
    opt_map.insert(
        serde_yaml::Value::String("ascii_punct".to_string()),
        serde_yaml::Value::Bool(toggles.ascii_punct),
    );
    opt_map.insert(
        serde_yaml::Value::String("traditionalization".to_string()),
        serde_yaml::Value::Bool(toggles.traditionalization),
    );
    opt_map.insert(
        serde_yaml::Value::String("simplification".to_string()),
        serde_yaml::Value::Bool(!toggles.traditionalization),
    );
    opt_map.insert(
        serde_yaml::Value::String("zh_simp".to_string()),
        serde_yaml::Value::Bool(!toggles.traditionalization),
    );
    opt_map.insert(
        serde_yaml::Value::String("emoji".to_string()),
        serde_yaml::Value::Bool(toggles.emoji),
    );
    opt_map.insert(
        serde_yaml::Value::String("search_single_char".to_string()),
        serde_yaml::Value::Bool(toggles.search_single_char),
    );
    let dict_comment_enabled = (toggles.dict_comment_chinese_to_english || toggles.dict_comment_english_to_chinese) && !toggles.spelling_hints;
    opt_map.insert(
        serde_yaml::Value::String("dict_comment".to_string()),
        serde_yaml::Value::Bool(dict_comment_enabled),
    );
    let ce_enabled = if toggles.spelling_hints { false } else { toggles.chinese_english };
    opt_map.insert(
        serde_yaml::Value::String("chinese_english".to_string()),
        serde_yaml::Value::Bool(ce_enabled),
    );

    if let Ok(serialized) = serde_yaml::to_string(&data) {
        let _ = fs::write(user_yaml_path, serialized);
    }
}

fn detect_page_keys_from_patch(patch: &serde_yaml::Value) -> Option<Vec<String>> {
    let mut found_bindings = false;
    let mut has_cp = false;
    let mut has_me = false;
    let mut has_br = false;

    let mut inspect_seq = |seq: &serde_yaml::Sequence| {
        for item in seq {
            if let Some(m) = item.as_mapping() {
                let accept = m.get(&serde_yaml::Value::String("accept".to_string()))
                    .and_then(|x| x.as_str())
                    .unwrap_or("");
                let send = m.get(&serde_yaml::Value::String("send".to_string()))
                    .and_then(|x| x.as_str())
                    .unwrap_or("");
                if accept == "comma" || accept == "period" || accept == "minus" || accept == "equal" || accept == "bracketleft" || accept == "bracketright" {
                    if send == "Page_Up" || send == "Page_Down" {
                        if accept == "comma" || accept == "period" {
                            has_cp = true;
                        } else if accept == "minus" || accept == "equal" {
                            has_me = true;
                        } else if accept == "bracketleft" || accept == "bracketright" {
                            has_br = true;
                        }
                    }
                }
            }
        }
    };

    if let Some(map) = patch.as_mapping() {
        for (k, v) in map {
            let k_str = k.as_str().unwrap_or("");
            if k_str == "key_binder/bindings/+" || k_str == "key_binder/bindings" {
                found_bindings = true;
                if let Some(seq) = v.as_sequence() {
                    inspect_seq(seq);
                }
            } else if k_str == "key_binder" {
                if let Some(km) = v.as_mapping() {
                    for (sub_k, sub_v) in km {
                        let sub_str = sub_k.as_str().unwrap_or("");
                        if sub_str == "bindings" || sub_str == "bindings/+" {
                            found_bindings = true;
                            if let Some(seq) = sub_v.as_sequence() {
                                inspect_seq(seq);
                            }
                        }
                    }
                }
            }
        }
    }

    if found_bindings {
        let mut res = Vec::new();
        if has_cp { res.push("comma_period".to_string()); }
        if has_me { res.push("minus_equal".to_string()); }
        if has_br { res.push("bracket".to_string()); }
        Some(res)
    } else {
        None
    }
}

pub fn load_unified_config(user_dir: &str) -> UnifiedFullConfig {
    let mut preset_schemes = load_preset_color_schemes(user_dir);
    let u_path = Path::new(user_dir);
    let mut style = WeaselStyleConfig::default();
    let mut app_options = Vec::new();
    let mut key_bindings = KeyBindingsConfig::default();
    let mut fuzzy_pinyin = FuzzyPinyinConfig::default();
    let mut rime_ice_toggles = RimeIceToggles::default();

    // 1. 读取外观与应用设置（兼容 weasel.custom.yaml、macOS 鼠须管 squirrel.custom.yaml 与 Linux Fcitx5 fcitx5.custom.yaml）
    let custom_files_to_try = if cfg!(target_os = "macos") {
        ["squirrel.custom.yaml", "weasel.custom.yaml", "fcitx5.custom.yaml"]
    } else if cfg!(target_os = "linux") || user_dir.contains("fcitx5") {
        ["fcitx5.custom.yaml", "weasel.custom.yaml", "squirrel.custom.yaml"]
    } else {
        ["weasel.custom.yaml", "squirrel.custom.yaml", "fcitx5.custom.yaml"]
    };
    let mut custom_file_path: Option<PathBuf> = None;
    for fname in &custom_files_to_try {
        let p = u_path.join(fname);
        if p.exists() {
            custom_file_path = Some(p);
            break;
        }
    }

    if let Some(cpath) = custom_file_path {
        let is_squirrel_file = cpath.file_name().and_then(|n| n.to_str()) == Some("squirrel.custom.yaml");
        if is_squirrel_file {
            style.border_width = 0;
        }
        if let Ok(c) = fs::read_to_string(&cpath) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(patch) = val.get("patch").and_then(|p| p.as_mapping()) {
                    let has_legacy_margin_x = patch.contains_key(&serde_yaml::Value::String("style/margin_x".to_string()));
                    // 使用 map 准确合并 flat 和 nested 的 app_options（inline_preedit 未显式指定时继承全局 style.inline_preedit）
                    let mut app_map: std::collections::BTreeMap<String, (bool, Option<bool>)> = std::collections::BTreeMap::new();

                    for (k, v) in patch {
                        if let Some(key_str) = k.as_str() {
                            match key_str {
                                "style/horizontal" => {
                                    if let Some(b) = v.as_bool() { style.horizontal = b; }
                                }
                                "style/candidate_list_layout" => {
                                    if let Some(s) = v.as_str() {
                                        if s.eq_ignore_ascii_case("linear") {
                                            style.horizontal = true;
                                        } else if s.eq_ignore_ascii_case("stacked") {
                                            style.horizontal = false;
                                        }
                                    }
                                }
                                "style/page_size" => {
                                    if let Some(u) = v.as_u64() { style.page_size = u as u32; }
                                }
                                "style/color_scheme" => {
                                    if let Some(s) = v.as_str() { style.color_scheme = s.to_string(); }
                                }
                                "style/color_scheme_dark" => {
                                    if let Some(s) = v.as_str() { style.color_scheme_dark = Some(s.to_string()); }
                                }
                                "style/font_face" => {
                                    if let Some(s) = v.as_str() { style.font_face = s.to_string(); }
                                }
                                "style/font_point" => {
                                    if let Some(u) = v.as_u64() { style.font_point = u as u32; }
                                }
                                "style/comment_font_face" | "comment_font_face" => {
                                    if let Some(s) = v.as_str() {
                                        if !s.trim().is_empty() {
                                            style.comment_font_face = Some(s.to_string());
                                        }
                                    }
                                }
                                "style/comment_font_point" | "comment_font_point" => {
                                    if let Some(u) = v.as_u64() { style.comment_font_point = Some(u as u32); }
                                }
                                "style/label_font_face" | "label_font_face" => {
                                    if let Some(s) = v.as_str() {
                                        if !s.trim().is_empty() {
                                            style.label_font_face = Some(s.to_string());
                                        }
                                    }
                                }
                                "style/label_font_point" | "label_font_point" => {
                                    if let Some(u) = v.as_u64() { style.label_font_point = Some(u as u32); }
                                }
                                "style/corner_radius" | "style/layout/corner_radius" | "corner_radius" => {
                                    if let Some(u) = v.as_u64() { style.corner_radius = u as u32; }
                                }
                                "style/hilited_corner_radius" | "style/layout/hilited_corner_radius" | "style/layout/round_corner" | "hilited_corner_radius" | "round_corner" => {
                                    if let Some(u) = v.as_u64() { style.hilited_corner_radius = u as u32; }
                                }
                                "style/border_width" | "style/layout/border_width" | "style/layout/border" | "border_width" => {
                                    if let Some(u) = v.as_u64() {
                                        if is_squirrel_file && !has_legacy_margin_x {
                                            // macOS 鼠须管中 style/border_width 表示窗口水平内边距 (margin_x)
                                            style.margin_x = u as u32;
                                        } else if !is_squirrel_file {
                                            style.border_width = u as u32;
                                        }
                                    }
                                }
                                "style/border_height" | "border_height" => {
                                    if let Some(u) = v.as_u64() {
                                        if is_squirrel_file {
                                            // macOS 鼠须管中 style/border_height 表示窗口垂直内边距 (margin_y)
                                            style.margin_y = u as u32;
                                        }
                                    }
                                }
                                "style/line_spacing" | "line_spacing" => {
                                    if let Some(u) = v.as_u64() {
                                        if is_squirrel_file {
                                            style.candidate_spacing = u as u32;
                                        }
                                    }
                                }
                                "style/margin_x" | "style/layout/margin_x" | "margin_x" => {
                                    if let Some(u) = v.as_u64() { style.margin_x = u as u32; }
                                }
                                "style/margin_y" | "style/layout/margin_y" | "margin_y" => {
                                    if let Some(u) = v.as_u64() { style.margin_y = u as u32; }
                                }
                                "style/spacing" | "style/layout/spacing" | "spacing" => {
                                    if let Some(u) = v.as_u64() { style.spacing = u as u32; }
                                }
                                "style/candidate_spacing" | "style/layout/candidate_spacing" | "candidate_spacing" => {
                                    if let Some(u) = v.as_u64() { style.candidate_spacing = u as u32; }
                                }
                                "style/inline_preedit" => {
                                    if let Some(b) = v.as_bool() { style.inline_preedit = b; }
                                }
                                "style/display_tray_icon" | "display_tray_icon" => {
                                    if let Some(b) = v.as_bool() { style.display_tray_icon = b; }
                                }
                                "show_notifications" => {
                                    if let Some(b) = v.as_bool() { style.show_notifications = b; }
                                }
                                "global_ascii" => {
                                    if let Some(b) = v.as_bool() { style.global_ascii = b; }
                                }
                                "style/layout/shadow_radius" | "style/shadow_radius" | "shadow_radius" => {
                                    if let Some(u) = v.as_u64() { style.shadow_radius = u as u32; }
                                }
                                "style/antialias_mode" => {
                                    if let Some(s) = v.as_str() { style.antialias_mode = Some(s.to_string()); }
                                }
                                "style/label_format" => {
                                    if let Some(s) = v.as_str() { style.label_format = Some(s.to_string()); }
                                }
                                "style/mark_text" => {
                                    if let Some(s) = v.as_str() { style.mark_text = Some(s.to_string()); }
                                }
                                "style/hover_type" => {
                                    if let Some(s) = v.as_str() { style.hover_type = Some(s.to_string()); }
                                }
                                "style/paging_on_scroll" => {
                                    if let Some(b) = v.as_bool() { style.paging_on_scroll = Some(b); }
                                }
                                "style/ascii_tip_follow_cursor" => {
                                    if let Some(b) = v.as_bool() { style.ascii_tip_follow_cursor = Some(b); }
                                }
                                "style/layout/shadow_offset_x" => {
                                    if let Some(i) = v.as_i64() { style.shadow_offset_x = Some(i as i32); }
                                }
                                "style/layout/shadow_offset_y" => {
                                    if let Some(i) = v.as_i64() { style.shadow_offset_y = Some(i as i32); }
                                }
                                "style/layout/hilite_padding_x" => {
                                    if let Some(i) = v.as_i64() { style.hilite_padding_x = Some(i as i32); }
                                }
                                "style/layout/hilite_padding_y" => {
                                    if let Some(i) = v.as_i64() { style.hilite_padding_y = Some(i as i32); }
                                }
                                _ => {
                                    if key_str.starts_with("app_options/") {
                                        let sub = key_str.replace("app_options/", "");
                                        if sub.ends_with("/ascii_mode") {
                                            let app_name = sub.replace("/ascii_mode", "");
                                            let entry = app_map.entry(app_name).or_insert((false, None));
                                            if let Some(b) = v.as_bool() { entry.0 = b; }
                                        } else if sub.ends_with("/inline_preedit") {
                                            let app_name = sub.replace("/inline_preedit", "");
                                            let entry = app_map.entry(app_name).or_insert((false, None));
                                            if let Some(b) = v.as_bool() { entry.1 = Some(b); }
                                        } else if sub.ends_with("/no_inline") {
                                            let app_name = sub.replace("/no_inline", "");
                                            let entry = app_map.entry(app_name).or_insert((false, None));
                                            if let Some(b) = v.as_bool() { entry.1 = Some(!b); }
                                        } else if sub.ends_with("/inline") {
                                            let app_name = sub.replace("/inline", "");
                                            let entry = app_map.entry(app_name).or_insert((false, None));
                                            if let Some(b) = v.as_bool() { entry.1 = Some(b); }
                                        } else if let Some(m) = v.as_mapping() {
                                            let ascii = m.get(&serde_yaml::Value::String("ascii_mode".to_string())).and_then(|b| b.as_bool()).unwrap_or(false);
                                            let inline = if let Some(no_in) = m.get(&serde_yaml::Value::String("no_inline".to_string())).and_then(|b| b.as_bool()) {
                                                Some(!no_in)
                                            } else if let Some(in_v) = m.get(&serde_yaml::Value::String("inline".to_string())).and_then(|b| b.as_bool()) {
                                                Some(in_v)
                                            } else {
                                                m.get(&serde_yaml::Value::String("inline_preedit".to_string())).and_then(|b| b.as_bool())
                                            };
                                            app_map.insert(sub, (ascii, inline));
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if let Some(style_obj) = patch.get(&serde_yaml::Value::String("style".to_string())) {
                        if let Some(b) = style_obj.get("horizontal").and_then(|v| v.as_bool()) { style.horizontal = b; }
                        if let Some(s) = style_obj.get("candidate_list_layout").and_then(|v| v.as_str()) {
                            if s.eq_ignore_ascii_case("linear") {
                                style.horizontal = true;
                            } else if s.eq_ignore_ascii_case("stacked") {
                                style.horizontal = false;
                            }
                        }
                        if let Some(u) = style_obj.get("page_size").and_then(|v| v.as_u64()) { style.page_size = u as u32; }
                        if let Some(s) = style_obj.get("color_scheme").and_then(|v| v.as_str()) { style.color_scheme = s.to_string(); }
                        if let Some(s) = style_obj.get("color_scheme_dark").and_then(|v| v.as_str()) { style.color_scheme_dark = Some(s.to_string()); }
                        if let Some(s) = style_obj.get("font_face").and_then(|v| v.as_str()) { style.font_face = s.to_string(); }
                        if let Some(u) = style_obj.get("font_point").and_then(|v| v.as_u64()) { style.font_point = u as u32; }
                        if let Some(u) = style_obj.get("corner_radius").and_then(|v| v.as_u64()) { style.corner_radius = u as u32; }
                        if let Some(u) = style_obj.get("border_width").and_then(|v| v.as_u64()) {
                            if is_squirrel_file { style.margin_x = u as u32; } else { style.border_width = u as u32; }
                        }
                        if let Some(u) = style_obj.get("border_height").and_then(|v| v.as_u64()) {
                            if is_squirrel_file { style.margin_y = u as u32; }
                        }
                        if let Some(u) = style_obj.get("line_spacing").and_then(|v| v.as_u64()) {
                            if is_squirrel_file { style.candidate_spacing = u as u32; }
                        }
                        if let Some(b) = style_obj.get("inline_preedit").and_then(|v| v.as_bool()) { style.inline_preedit = b; }
                    }

                    if let Some(app_obj) = patch.get(&serde_yaml::Value::String("app_options".to_string())).and_then(|o| o.as_mapping()) {
                        for (ak, av) in app_obj {
                            if let Some(app_name) = ak.as_str() {
                                let ascii = av.get("ascii_mode").and_then(|b| b.as_bool()).unwrap_or(false);
                                let inline = if let Some(no_in) = av.get("no_inline").and_then(|b| b.as_bool()) {
                                    Some(!no_in)
                                } else if let Some(in_v) = av.get("inline").and_then(|b| b.as_bool()) {
                                    Some(in_v)
                                } else {
                                    av.get("inline_preedit").and_then(|b| b.as_bool())
                                };
                                app_map.insert(app_name.to_string(), (ascii, inline));
                            }
                        }
                    }

                    // 转换为 Vec<AppOptionItem>（未显式覆写时自动继承全局 style.inline_preedit）
                    for (app_name, (ascii, inline)) in app_map {
                        app_options.push(AppOptionItem {
                            app_name,
                            ascii_mode: ascii,
                            inline_preedit: inline.unwrap_or(style.inline_preedit),
                        });
                    }

                    let ensure_scheme = |schemes: &mut Vec<ColorSchemeItem>, sid: &str| -> usize {
                        if let Some(pos) = schemes.iter().position(|s| s.id == sid) {
                            pos
                        } else {
                            schemes.push(ColorSchemeItem {
                                id: sid.to_string(),
                                name: sid.to_string(),
                                author: "User".to_string(),
                                color_format: None,
                                back_color: "#FFFFFF".to_string(),
                                text_color: "#000000".to_string(),
                                label_color: "#888888".to_string(),
                                candidate_text_color: "#000000".to_string(),
                                hilited_text_color: "#FFFFFF".to_string(),
                                hilited_back_color: "#3498DB".to_string(),
                                hilited_candidate_text_color: Some("#FFFFFF".to_string()),
                                hilited_candidate_back_color: Some("#3498DB".to_string()),
                                hilited_comment_text_color: None,
                                hilited_mark_color: None,
                                shadow_color: None,
                                border_color: "#E2E8F0".to_string(),
                                comment_text_color: "#888888".to_string(),
                            });
                            schemes.len() - 1
                        }
                    };

                    // 首先提取 weasel.custom.yaml 中各配色方案可能定制的 color_format 设置
                    for (k, v) in patch {
                        if let Some(key_str) = k.as_str() {
                            if key_str.starts_with("preset_color_schemes/") {
                                let parts: Vec<&str> = key_str.split('/').collect();
                                if parts.len() >= 3 && parts[2] == "color_format" {
                                    let sid = parts[1];
                                    let idx = ensure_scheme(&mut preset_schemes, sid);
                                    if let Some(fmt_str) = v.as_str() {
                                        preset_schemes[idx].color_format = Some(fmt_str.to_string());
                                    }
                                }
                            }
                        }
                    }
                    if let Some(pcs) = patch.get(&serde_yaml::Value::String("preset_color_schemes".to_string())).and_then(|m| m.as_mapping()) {
                        for (sk, sv) in pcs {
                            if let Some(sid) = sk.as_str() {
                                let idx = ensure_scheme(&mut preset_schemes, sid);
                                if let Some(fmt_val) = sv.get("color_format").and_then(|f| f.as_str()) {
                                    preset_schemes[idx].color_format = Some(fmt_val.to_string());
                                }
                            }
                        }
                    }

                    // 读取 weasel.custom.yaml 中对预设配色的自定义覆写
                    for (k, v) in patch {
                        if let Some(key_str) = k.as_str() {
                            if key_str.starts_with("preset_color_schemes/") {
                                let parts: Vec<&str> = key_str.split('/').collect();
                                if parts.len() >= 3 {
                                    let sid = parts[1];
                                    let field = parts[2];
                                    if field == "color_format" {
                                        continue;
                                    }
                                    let idx = ensure_scheme(&mut preset_schemes, sid);
                                    let scheme = &mut preset_schemes[idx];
                                    // Rime (Weasel & Squirrel) 未显式声明 color_format 时默认格式为 abgr (0xBBGGRR)，绝不可默认按 rgba 解析否则重载时红蓝反转！
                                    let fmt = scheme.color_format.as_deref().unwrap_or("abgr");
                                    let color_val = parse_weasel_color(v, fmt).unwrap_or_else(|| hex_color_normalize(v));
                                    match field {
                                        "name" => if let Some(s) = v.as_str() { scheme.name = s.to_string(); },
                                        "author" => if let Some(s) = v.as_str() { scheme.author = s.to_string(); },
                                        "back_color" => scheme.back_color = color_val,
                                        "text_color" => scheme.text_color = color_val,
                                        "label_color" => scheme.label_color = color_val,
                                        "candidate_text_color" => scheme.candidate_text_color = color_val,
                                        "hilited_text_color" => scheme.hilited_text_color = color_val,
                                        "hilited_back_color" => scheme.hilited_back_color = color_val,
                                        "hilited_candidate_text_color" => scheme.hilited_candidate_text_color = Some(color_val),
                                        "hilited_candidate_back_color" => scheme.hilited_candidate_back_color = Some(color_val),
                                        "hilited_comment_text_color" => scheme.hilited_comment_text_color = Some(color_val),
                                        "hilited_mark_color" => scheme.hilited_mark_color = Some(color_val),
                                        "shadow_color" => scheme.shadow_color = Some(color_val),
                                        "border_color" => scheme.border_color = color_val,
                                        "comment_text_color" => scheme.comment_text_color = color_val,
                                        _ => {}
                                    }
                                }
                            }
                        }
                    }

                    if let Some(pcs) = patch.get(&serde_yaml::Value::String("preset_color_schemes".to_string())).and_then(|m| m.as_mapping()) {
                        for (sk, sv) in pcs {
                            if let Some(sid) = sk.as_str() {
                                let idx = ensure_scheme(&mut preset_schemes, sid);
                                let scheme = &mut preset_schemes[idx];
                                let fmt = scheme.color_format.as_deref().unwrap_or("abgr");
                                let parse = |v: &serde_yaml::Value| parse_weasel_color(v, fmt).unwrap_or_else(|| hex_color_normalize(v));
                                if let Some(v) = sv.get("name").and_then(|n| n.as_str()) { scheme.name = v.to_string(); }
                                if let Some(v) = sv.get("author").and_then(|a| a.as_str()) { scheme.author = v.to_string(); }
                                if let Some(v) = sv.get("back_color") { scheme.back_color = parse(v); }
                                if let Some(v) = sv.get("text_color") { scheme.text_color = parse(v); }
                                if let Some(v) = sv.get("label_color") { scheme.label_color = parse(v); }
                                if let Some(v) = sv.get("candidate_text_color") { scheme.candidate_text_color = parse(v); }
                                if let Some(v) = sv.get("hilited_text_color") { scheme.hilited_text_color = parse(v); }
                                if let Some(v) = sv.get("hilited_back_color") { scheme.hilited_back_color = parse(v); }
                                if let Some(v) = sv.get("hilited_candidate_text_color") { scheme.hilited_candidate_text_color = Some(parse(v)); }
                                if let Some(v) = sv.get("hilited_candidate_back_color") { scheme.hilited_candidate_back_color = Some(parse(v)); }
                                if let Some(v) = sv.get("hilited_comment_text_color") { scheme.hilited_comment_text_color = Some(parse(v)); }
                                if let Some(v) = sv.get("hilited_mark_color") { scheme.hilited_mark_color = Some(parse(v)); }
                                if let Some(v) = sv.get("shadow_color") { scheme.shadow_color = Some(parse(v)); }
                                if let Some(v) = sv.get("border_color") { scheme.border_color = parse(v); }
                                if let Some(v) = sv.get("comment_text_color") { scheme.comment_text_color = parse(v); }
                            }
                        }
                    }
                }
            }
        }
    }

    for scheme in &mut preset_schemes {
        if scheme.hilited_comment_text_color.is_none() && scheme.id == "cool_breeze" {
            scheme.hilited_comment_text_color = Some(scheme.candidate_text_color.clone());
        }
    }

    // 2. 读取 default.custom.yaml 真实方案及按键
    let schemas = scan_actual_installed_schemas(user_dir);
    let mut switcher_hotkeys_customized = false;
    let default_custom = u_path.join("default.custom.yaml");
    if default_custom.exists() {
        if let Ok(c) = fs::read_to_string(&default_custom) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(patch) = val.get("patch") {
                    if let Some(ps) = patch
                        .get("menu/page_size")
                        .and_then(|v| v.as_u64())
                        .or_else(|| patch.get("menu").and_then(|m| m.get("page_size")).and_then(|v| v.as_u64()))
                    {
                        if ps >= 1 && ps <= 10 {
                            style.page_size = ps as u32;
                        }
                    }
                    if let Some(b) = detect_switch_reset(&val, "traditionalization") { rime_ice_toggles.traditionalization = b; }
                    if let Some(b) = detect_switch_reset(&val, "full_shape") { rime_ice_toggles.full_shape = b; }
                    if let Some(b) = detect_switch_reset(&val, "ascii_punct") { rime_ice_toggles.ascii_punct = b; }
                    if let Some(b) = detect_switch_reset(&val, "search_single_char") { rime_ice_toggles.search_single_char = b; }
                    if let Some(b) = detect_switch_reset(&val, "emoji") { rime_ice_toggles.emoji = b; }

                    if let Some(ak) = patch.get("ascii_composer/switch_key") {
                        if let Some(s) = ak.get("Caps_Lock").and_then(|v| v.as_str()) { key_bindings.caps_lock = s.to_string(); }
                        if let Some(s) = ak.get("Shift_L").and_then(|v| v.as_str()) { key_bindings.shift_l = s.to_string(); }
                        if let Some(s) = ak.get("Shift_R").and_then(|v| v.as_str()) { key_bindings.shift_r = s.to_string(); }
                        if let Some(s) = ak.get("Control_L").and_then(|v| v.as_str()) { key_bindings.control_l = s.to_string(); }
                        if let Some(s) = ak.get("Control_R").and_then(|v| v.as_str()) { key_bindings.control_r = s.to_string(); }
                    }
                    if let Some(b) = patch.get("ascii_composer/good_old_caps_lock").and_then(|v| v.as_bool()) {
                        key_bindings.good_old_caps_lock = b;
                    }

                    if let Some(hk) = patch.get("switcher/hotkeys").or_else(|| patch.get("switcher").and_then(|s| s.get("hotkeys"))) {
                        if let Some(seq) = hk.as_sequence() {
                            let mut list: Vec<String> = seq.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
                            if list.iter().any(|k| k == "Control+asciitilde" || k == "Control+Shift+asciitilde") {
                                if !list.contains(&"Control+Shift+grave".to_string()) {
                                    list.push("Control+Shift+grave".to_string());
                                }
                            }
                            list.retain(|k| k != "Control+asciitilde" && k != "Control+Shift+asciitilde");
                            // 允许用户显式设置 switcher/hotkeys: []（一个都不设置），保留空数组不回退默认值
                            key_bindings.switcher_hotkeys = list;
                            switcher_hotkeys_customized = true;
                        }
                    }

                    if let Some(keys) = detect_page_keys_from_patch(patch) {
                        key_bindings.page_up_down_keys = keys;
                    }

                    // 支持从 default.custom.yaml 中读取 app_options (Linux / 全局配置规范)
                    if let Some(patch_map) = patch.as_mapping() {
                        let mut default_app_map: std::collections::BTreeMap<String, (bool, bool)> = std::collections::BTreeMap::new();
                        for (k, v) in patch_map {
                            if let Some(key_str) = k.as_str() {
                                if key_str.starts_with("app_options/") {
                                    let sub = key_str.replace("app_options/", "");
                                    if sub.ends_with("/ascii_mode") {
                                        let app_name = sub.replace("/ascii_mode", "");
                                        let entry = default_app_map.entry(app_name).or_insert((false, true));
                                        if let Some(b) = v.as_bool() { entry.0 = b; }
                                    } else if sub.ends_with("/inline_preedit") {
                                        let app_name = sub.replace("/inline_preedit", "");
                                        let entry = default_app_map.entry(app_name).or_insert((false, true));
                                        if let Some(b) = v.as_bool() { entry.1 = b; }
                                    } else if let Some(m) = v.as_mapping() {
                                        let ascii = m.get(&serde_yaml::Value::String("ascii_mode".to_string())).and_then(|b| b.as_bool()).unwrap_or(false);
                                        let inline = m.get(&serde_yaml::Value::String("inline_preedit".to_string())).and_then(|b| b.as_bool()).unwrap_or(true);
                                        default_app_map.insert(sub, (ascii, inline));
                                    }
                                }
                            }
                        }
                        if let Some(app_obj) = patch.get(&serde_yaml::Value::String("app_options".to_string())).and_then(|o| o.as_mapping()) {
                            for (app_key, app_val) in app_obj {
                                if let Some(app_name) = app_key.as_str() {
                                    let ascii = app_val.get(&serde_yaml::Value::String("ascii_mode".to_string())).and_then(|v| v.as_bool()).unwrap_or(false);
                                    let inline = app_val.get(&serde_yaml::Value::String("inline_preedit".to_string())).and_then(|v| v.as_bool()).unwrap_or(true);
                                    default_app_map.insert(app_name.to_string(), (ascii, inline));
                                }
                            }
                        }
                        for (name, (ascii, inline)) in default_app_map {
                            if !app_options.iter().any(|a| a.app_name == name) {
                                app_options.push(AppOptionItem {
                                    app_name: name,
                                    ascii_mode: ascii,
                                    inline_preedit: inline,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    if app_options.is_empty() {
        let is_linux = cfg!(target_os = "linux") || user_dir.contains("fcitx5") || user_dir.contains("ibus");
        let is_macos = cfg!(target_os = "macos") || user_dir.contains("Library/Rime");

        if is_linux {
            app_options = vec![
                AppOptionItem { app_name: "gnome-terminal".to_string(), ascii_mode: true, inline_preedit: false },
                AppOptionItem { app_name: "konsole".to_string(), ascii_mode: true, inline_preedit: false },
                AppOptionItem { app_name: "kitty".to_string(), ascii_mode: true, inline_preedit: false },
                AppOptionItem { app_name: "code".to_string(), ascii_mode: false, inline_preedit: true },
            ];
        } else if is_macos {
            app_options = vec![
                AppOptionItem { app_name: "com.apple.Terminal".to_string(), ascii_mode: true, inline_preedit: false },
                AppOptionItem { app_name: "com.googlecode.iterm2".to_string(), ascii_mode: true, inline_preedit: false },
                AppOptionItem { app_name: "com.microsoft.VSCode".to_string(), ascii_mode: false, inline_preedit: true },
            ];
        } else {
            app_options = vec![
                AppOptionItem { app_name: "cmd.exe".to_string(), ascii_mode: true, inline_preedit: false },
                AppOptionItem { app_name: "powershell.exe".to_string(), ascii_mode: true, inline_preedit: false },
                AppOptionItem { app_name: "windowsterminal.exe".to_string(), ascii_mode: true, inline_preedit: false },
                AppOptionItem { app_name: "code.exe".to_string(), ascii_mode: false, inline_preedit: true },
            ];
        }
    }

    // 若未在 default.custom.yaml 中定制，尝试读取 default.yaml 默认的 switcher/hotkeys
    let default_yaml_file = u_path.join("default.yaml");
    if !switcher_hotkeys_customized && default_yaml_file.exists() && key_bindings.switcher_hotkeys == default_switcher_hotkeys() {
        if let Ok(c) = fs::read_to_string(&default_yaml_file) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(hk) = val.get("switcher").and_then(|s| s.get("hotkeys")).and_then(|h| h.as_sequence()) {
                    let mut list: Vec<String> = hk.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
                    if list.iter().any(|k| k == "Control+asciitilde" || k == "Control+Shift+asciitilde") {
                        if !list.contains(&"Control+Shift+grave".to_string()) {
                            list.push("Control+Shift+grave".to_string());
                        }
                    }
                    list.retain(|k| k != "Control+asciitilde" && k != "Control+Shift+asciitilde");
                    if !list.is_empty() {
                        key_bindings.switcher_hotkeys = list;
                    }
                }
            }
        }
    }

    // 2.5 探测活跃及主流方案（rime_ice, rime_frost, rime_mint, wanxiang 等）的基础 switches 和用户 patch 补丁
    // 优先加载兜底基础方案，最后加载用户当前启用的主方案，确保用户当前方案具备最高覆盖优先级
    let mut candidate_schema_ids = vec![
        "rime_frost".to_string(),
        "rime_mint".to_string(),
        "wanxiang".to_string(),
        "rime_ice".to_string(),
    ];
    let primary_schema_id = schemas.iter().find(|s| s.enabled && s.id != "radical_pinyin" && s.id != "wanxiang_reverse").map(|s| s.id.clone());
    for s in schemas.iter().rev() {
        if s.enabled && Some(&s.id) != primary_schema_id.as_ref() {
            candidate_schema_ids.retain(|id| id != &s.id);
            candidate_schema_ids.push(s.id.clone());
        }
    }
    if let Some(ref pid) = primary_schema_id {
        candidate_schema_ids.retain(|id| id != pid);
        candidate_schema_ids.push(pid.clone());
    }

    let detect_any_switch = |val: &serde_yaml::Value, names: &[&str]| -> Option<bool> {
        for name in names {
            if let Some(b) = detect_switch_reset(val, name) {
                return Some(b);
            }
        }
        None
    };

    // 先读各方案的基础 schema.yaml 默认状态
    let mut has_custom_pin = false;
    for sid in &candidate_schema_ids {
        let schema_path = u_path.join(format!("{}.schema.yaml", sid));
        if schema_path.exists() {
            if let Ok(c) = fs::read_to_string(&schema_path) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                    if let Some(b) = detect_any_switch(&val, &["traditionalization", "transcription", "s2t"]) {
                        rime_ice_toggles.traditionalization = b;
                    }
                    if let Some(b) = detect_switch_reset(&val, "full_shape") { rime_ice_toggles.full_shape = b; }
                    if let Some(b) = detect_switch_reset(&val, "ascii_punct") { rime_ice_toggles.ascii_punct = b; }
                    if let Some(b) = detect_any_switch(&val, &["search_single_char", "char_priority"]) {
                        rime_ice_toggles.search_single_char = b;
                    }
                    if let Some(b) = detect_any_switch(&val, &["emoji", "emoji_suggestion"]) {
                        rime_ice_toggles.emoji = b;
                    }
                    if let Some(b) = detect_switch_reset(&val, "chinese_english") { rime_ice_toggles.chinese_english = b; }
                    if let Some(b) = detect_switch_reset(&val, "mars") { rime_ice_toggles.mars = b; }
                    if let Some(b) = detect_switch_reset(&val, "chaifen") { rime_ice_toggles.chaifen = b; }
                    if let Some(b) = detect_switch_reset(&val, "pin_cand") { rime_ice_toggles.pin_cand = b; }
                    if let Some(b) = detect_switch_reset(&val, "tone_display") { rime_ice_toggles.tone_display = b; }
                    if let Some(b) = detect_switch_reset(&val, "super_tips") { rime_ice_toggles.super_tips = b; }
                    if let Some(b) = detect_switch_reset(&val, "charset_filter") { rime_ice_toggles.charset_filter = b; }
                    if let Some(b) = detect_switch_reset(&val, "abbrev") { rime_ice_toggles.abbrev = b; }
                    if let Some(m) = detect_user_predict_mode(&val, user_dir, sid) { rime_ice_toggles.user_predict_mode = m; }
                    if let Some(b) = detect_switch_reset(&val, "tone_hint") { rime_ice_toggles.spelling_hints = b; }
                    if !sid.starts_with("wanxiang") {
                        if let Some(b) = detect_spelling_hints_from_val(&val) { rime_ice_toggles.spelling_hints = b; }
                    }
                    if let Some(b) = detect_switch_reset(&val, "dict_comment") { rime_ice_toggles.dict_comment = b; }
                    if let Some(dc) = val.get("dict_comment_filter") {
                        if let Some(b) = dc.get("enable_chinese_to_english").and_then(|v| v.as_bool()) {
                            rime_ice_toggles.dict_comment_chinese_to_english = b;
                        }
                        if let Some(b) = dc.get("enable_chinese_to_japanese").and_then(|v| v.as_bool()) {
                            rime_ice_toggles.dict_comment_chinese_to_japanese = b;
                        }
                        if let Some(b) = dc.get("enable_english_to_chinese").and_then(|v| v.as_bool()) {
                            rime_ice_toggles.dict_comment_english_to_chinese = b;
                        }
                        if let Some(u) = dc.get("max_defs").and_then(|v| v.as_u64()) {
                            rime_ice_toggles.dict_comment_max_defs = u as u32;
                        }
                        if let Some(u) = dc.get("max_length").and_then(|v| v.as_u64()) {
                            rime_ice_toggles.dict_comment_max_length = u as u32;
                        }
                        if rime_ice_toggles.dict_comment_chinese_to_english && rime_ice_toggles.dict_comment_chinese_to_japanese {
                            let use_ja = detect_switch_reset(&val, "dict_lang").unwrap_or(false);
                            rime_ice_toggles.dict_comment_chinese_to_japanese = use_ja;
                            rime_ice_toggles.dict_comment_chinese_to_english = !use_ja;
                        }
                    } else if let Some(use_ja) = detect_switch_reset(&val, "dict_lang") {
                        if rime_ice_toggles.dict_comment_chinese_to_english {
                            rime_ice_toggles.dict_comment_chinese_to_japanese = use_ja;
                            rime_ice_toggles.dict_comment_chinese_to_english = !use_ja;
                        }
                    }
                    detect_sorting_and_pin_from_val(&val, &mut rime_ice_toggles, &mut has_custom_pin, false);

                    if let Some(translators) = val.get("engine").and_then(|e| e.get("translators")) {
                        let trans_text = serde_yaml::to_string(translators).unwrap_or_default();
                        rime_ice_toggles.enable_melt_eng = trans_text.contains("melt_eng");
                    }
                }
            }
        }
    }

    // 先读 user.yaml 中的运行时用户选项作为备选基准
    let user_yaml_path = u_path.join("user.yaml");
    if user_yaml_path.exists() {
        if let Ok(c) = fs::read_to_string(&user_yaml_path) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                if let Some(opts) = val.get("var").and_then(|v| v.get("option")) {
                    if let Some(b) = opts.get("full_shape").and_then(|v| v.as_bool()) {
                        rime_ice_toggles.full_shape = b;
                    }
                    if let Some(b) = opts.get("ascii_punct").and_then(|v| v.as_bool()) {
                        rime_ice_toggles.ascii_punct = b;
                    }
                    if let Some(b) = opts.get("traditionalization").and_then(|v| v.as_bool()) {
                        rime_ice_toggles.traditionalization = b;
                    } else if let Some(b) = opts.get("zh_simp").or_else(|| opts.get("simplification")).and_then(|v| v.as_bool()) {
                        rime_ice_toggles.traditionalization = !b;
                    }
                    if let Some(b) = opts.get("emoji").and_then(|v| v.as_bool()) {
                        rime_ice_toggles.emoji = b;
                    }
                    if let Some(b) = opts.get("search_single_char").and_then(|v| v.as_bool()) {
                        rime_ice_toggles.search_single_char = b;
                    }
                    if let Some(b) = opts.get("dict_comment").and_then(|v| v.as_bool()) {
                        rime_ice_toggles.dict_comment = b;
                    }
                    if let Some(b) = opts.get("chinese_english").and_then(|v| v.as_bool()) {
                        rime_ice_toggles.chinese_english = b;
                    }
                }
            }
        }
    }

    // 再读取用户针对方案的 custom.yaml 补丁（拥有最高优先级覆盖，保证用户设定绝对生效）
    for sid in &candidate_schema_ids {
        let custom_path = u_path.join(format!("{}.custom.yaml", sid));
        if custom_path.exists() {
            if let Ok(c) = fs::read_to_string(&custom_path) {
                let parsed_val = match serde_yaml::from_str::<serde_yaml::Value>(&c) {
                    Ok(val) => Some(val),
                    Err(_) => {
                        let cleaned = clean_duplicate_yaml_keys(&c);
                        serde_yaml::from_str::<serde_yaml::Value>(&cleaned).ok()
                    }
                };
                if let Some(val) = parsed_val {
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["traditionalization", "transcription", "s2t"]) {
                        rime_ice_toggles.traditionalization = b;
                    }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["full_shape"]) { rime_ice_toggles.full_shape = b; }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["ascii_punct"]) { rime_ice_toggles.ascii_punct = b; }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["search_single_char", "char_priority"]) {
                        rime_ice_toggles.search_single_char = b;
                    }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["emoji", "emoji_suggestion"]) {
                        rime_ice_toggles.emoji = b;
                    }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["chinese_english"]) { rime_ice_toggles.chinese_english = b; }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["mars"]) { rime_ice_toggles.mars = b; }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["chaifen"]) { rime_ice_toggles.chaifen = b; }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["pin_cand"]) { rime_ice_toggles.pin_cand = b; }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["tone_display"]) { rime_ice_toggles.tone_display = b; }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["super_tips"]) { rime_ice_toggles.super_tips = b; }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["charset_filter"]) { rime_ice_toggles.charset_filter = b; }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["abbrev"]) { rime_ice_toggles.abbrev = b; }
                    if let Some(m) = detect_user_predict_mode(&val, user_dir, sid) { rime_ice_toggles.user_predict_mode = m; }
                    if !sid.starts_with("wanxiang") {
                        if let Some(b) = detect_spelling_hints_from_val(&val) { rime_ice_toggles.spelling_hints = b; }
                    }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["tone_hint"]) {
                        rime_ice_toggles.spelling_hints = b;
                    }
                    if let Some(b) = detect_schema_switch_state(&val, user_dir, sid, &["dict_comment"]) {
                        rime_ice_toggles.dict_comment = b;
                    }

                    if let Some(patch) = val.get("patch") {
                        if sid.starts_with("wanxiang") {
                            read_wanxiang_engine_toggles_from_patch(patch, &mut rime_ice_toggles);
                        }
                        if let Some(dc) = patch.get("dict_comment_filter") {
                            if let Some(b) = dc.get("enable_chinese_to_english").and_then(|v| v.as_bool()) {
                                rime_ice_toggles.dict_comment_chinese_to_english = b;
                            }
                            if let Some(b) = dc.get("enable_chinese_to_japanese").and_then(|v| v.as_bool()) {
                                rime_ice_toggles.dict_comment_chinese_to_japanese = b;
                            }
                            if let Some(b) = dc.get("enable_english_to_chinese").and_then(|v| v.as_bool()) {
                                rime_ice_toggles.dict_comment_english_to_chinese = b;
                            }
                            if let Some(u) = dc.get("max_defs").and_then(|v| v.as_u64()) {
                                rime_ice_toggles.dict_comment_max_defs = u as u32;
                            }
                            if let Some(u) = dc.get("max_length").and_then(|v| v.as_u64()) {
                                rime_ice_toggles.dict_comment_max_length = u as u32;
                            }
                            if rime_ice_toggles.dict_comment_chinese_to_english && rime_ice_toggles.dict_comment_chinese_to_japanese {
                                let use_ja = detect_schema_switch_state(&val, user_dir, sid, &["dict_lang"]).unwrap_or(false);
                                rime_ice_toggles.dict_comment_chinese_to_japanese = use_ja;
                                rime_ice_toggles.dict_comment_chinese_to_english = !use_ja;
                            }
                        }

                        // 探测英文混输补全 (melt_eng)
                        if let Some(translators) = patch.get("engine/translators") {
                            let text = serde_yaml::to_string(translators).unwrap_or_default();
                            rime_ice_toggles.enable_melt_eng = text.contains("melt_eng");
                        }

                        // 探测部件拆字反查 (radical_pinyin)
                        if let Some(rad) = patch.get("recognizer/patterns/radical_lookup") {
                            if let Some(s) = rad.as_str() {
                                rime_ice_toggles.enable_radical_pinyin = !s.trim().is_empty();
                            } else if rad.is_null() {
                                rime_ice_toggles.enable_radical_pinyin = false;
                            }
                        }

                        // Octagram 语言模型探测（记录是否被 custom 显式覆盖）
                        let mut grammar_explicitly_set = false;
                        let lang_val = patch.get("grammar/language")
                            .or_else(|| patch.get("grammar").and_then(|g| g.get("language")));
                        if let Some(v) = lang_val {
                            grammar_explicitly_set = true;
                            if let Some(lang) = v.as_str() {
                                let trimmed = lang.trim();
                                if !trimmed.is_empty() && trimmed != "~" && trimmed != "null" {
                                    rime_ice_toggles.enable_grammar = true;
                                    rime_ice_toggles.grammar_model = trimmed.to_string();
                                } else {
                                    rime_ice_toggles.enable_grammar = false;
                                }
                            } else if v.is_null() {
                                rime_ice_toggles.enable_grammar = false;
                            }
                        }
                        if !grammar_explicitly_set && !rime_ice_toggles.enable_grammar {
                            let base_schema_path = u_path.join(format!("{}.schema.yaml", sid));
                            if base_schema_path.exists() {
                                if let Ok(sc) = fs::read_to_string(&base_schema_path) {
                                    if let Ok(sval) = serde_yaml::from_str::<serde_yaml::Value>(&sc) {
                                        if let Some(lang) = sval.get("grammar").and_then(|g| g.get("language")).and_then(|v| v.as_str()) {
                                            let trimmed = lang.trim();
                                            if !trimmed.is_empty() && trimmed != "~" && trimmed != "null" {
                                                rime_ice_toggles.enable_grammar = true;
                                                rime_ice_toggles.grammar_model = trimmed.to_string();
                                                if let Some(max_l) = sval.get("grammar").and_then(|g| g.get("collocation_max_length")).and_then(|v| v.as_u64()) {
                                                    rime_ice_toggles.grammar_collocation_max_length = max_l as u32;
                                                }
                                                if let Some(min_l) = sval.get("grammar").and_then(|g| g.get("collocation_min_length")).and_then(|v| v.as_u64()) {
                                                    rime_ice_toggles.grammar_collocation_min_length = min_l as u32;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if let Some(max_l) = patch.get("grammar/collocation_max_length").and_then(|v| v.as_u64())
                            .or_else(|| patch.get("grammar").and_then(|g| g.get("collocation_max_length")).and_then(|v| v.as_u64()))
                        {
                            rime_ice_toggles.grammar_collocation_max_length = max_l as u32;
                        }
                        if let Some(min_l) = patch.get("grammar/collocation_min_length").and_then(|v| v.as_u64())
                            .or_else(|| patch.get("grammar").and_then(|g| g.get("collocation_min_length")).and_then(|v| v.as_u64()))
                        {
                            rime_ice_toggles.grammar_collocation_min_length = min_l as u32;
                        }

                        // 模糊音探测
                        if let Some(algebra) = patch.get("speller/algebra").or_else(|| patch.get("speller/algebra/+")) {
                            let text = serde_yaml::to_string(algebra).unwrap_or_default();
                            if text.contains("derive/^([zcs])h/$1/") { fuzzy_pinyin.z_zh = true; fuzzy_pinyin.c_ch = true; fuzzy_pinyin.s_sh = true; }
                            if text.contains("derive/^l/n/") { fuzzy_pinyin.l_n = true; }
                            if text.contains("derive/^f/h/") { fuzzy_pinyin.f_h = true; }
                            if text.contains("derive/^l/r/") { fuzzy_pinyin.l_r = true; }
                            if text.contains("derive/an$/ang/") { fuzzy_pinyin.an_ang = true; }
                            if text.contains("derive/en$/eng/") { fuzzy_pinyin.en_eng = true; }
                            if text.contains("derive/in$/ing/") { fuzzy_pinyin.in_ing = true; }
                            if text.contains("derive/ian$/iang/") { fuzzy_pinyin.ian_iang = true; }
                            if text.contains("derive/uan$/uang/") { fuzzy_pinyin.uan_uang = true; }
                        }

                        // 翻页按键多选探测
                        if let Some(keys) = detect_page_keys_from_patch(patch) {
                            key_bindings.page_up_down_keys = keys;
                        }

                        // 词库探测
                        let patch_text = serde_yaml::to_string(patch).unwrap_or_default();
                        if patch_text.contains("41448") {
                            rime_ice_toggles.dict_large_char = true;
                        }

                        detect_sorting_and_pin_from_val(patch, &mut rime_ice_toggles, &mut has_custom_pin, true);
                    }
                }
            }
        }
    }

    // 探测扩展词典清单与主词典中的子表勾选状态
    let target_schema = primary_schema_id.as_deref().unwrap_or("rime_ice");
    detect_dict_mount_states(&u_path, target_schema, &mut rime_ice_toggles);

    // 探测英文大小写派生规则 (melt_eng)
    let melt_custom = u_path.join("melt_eng.custom.yaml");
    if melt_custom.exists() {
        if let Ok(c) = fs::read_to_string(&melt_custom) {
            if c.contains("derive/^.+$/\\L$0/") || c.contains("derive/^.+$/\\L$0") || (c.contains("derive/^.+$/") && !c.contains("derive/^.{4,}$/")) {
                rime_ice_toggles.melt_eng_all_case = true;
            } else if c.contains("derive/^.{4,}$/") {
                rime_ice_toggles.melt_eng_all_case = false;
            }
        }
    } else {
        let melt_schema = u_path.join("melt_eng.schema.yaml");
        if melt_schema.exists() {
            if let Ok(c) = fs::read_to_string(&melt_schema) {
                if c.contains("derive/^.+$/\\L$0/") || c.contains("derive/^.+$/\\L$0") || (c.contains("derive/^.+$/") && !c.contains("derive/^.{4,}$/")) {
                    rime_ice_toggles.melt_eng_all_case = true;
                } else if c.contains("derive/^.{4,}$/") {
                    rime_ice_toggles.melt_eng_all_case = false;
                }
            }
        }
    }


    // 若未显式配置语言模型名称但目录下检测到了 .gram 模型，预填默认模型
    if rime_ice_toggles.grammar_model.is_empty() {
        let scanned_models = crate::detector::scan_grammar_models(&u_path);
        if let Some(first) = scanned_models.first() {
            rime_ice_toggles.grammar_model = first.name.clone();
        }
    }

    // 探测打字统计模块是否已开启生效
    let lua_file = u_path.join("lua").join("input_stats.lua");
    let mut stats_patch_detected = false;
    for fname in &["rime_ice.custom.yaml", "rime_frost.custom.yaml", "rime_mint.custom.yaml", "wanxiang.custom.yaml"] {
        if let Ok(c) = fs::read_to_string(u_path.join(fname)) {
            if c.contains("lua_filter@*input_stats") {
                stats_patch_detected = true;
                break;
            }
        }
    }
    if !stats_patch_detected {
        for s in &schemas {
            if s.enabled {
                if let Ok(c) = fs::read_to_string(u_path.join(format!("{}.custom.yaml", s.id))) {
                    if c.contains("lua_filter@*input_stats") {
                        stats_patch_detected = true;
                        break;
                    }
                }
            }
        }
    }
    rime_ice_toggles.enable_typing_stats = lua_file.exists() && stats_patch_detected;

    let dict_files = scan_installed_dicts(user_dir);
    let custom_dicts = scan_custom_dicts(user_dir);
    let custom_punct_rules = load_custom_punct_rules(user_dir);
    let custom_lua_scripts = scan_custom_lua_scripts(user_dir);
    let shi_emoji_installed = u_path.join("lua").join("shi_emoji").join("filter.lua").exists();
    let shi_emoji = load_custom_patches_meta(user_dir).shi_emoji.unwrap_or_default();

    UnifiedFullConfig {
        style,
        preset_schemes,
        app_options,
        key_bindings,
        fuzzy_pinyin,
        rime_ice_toggles,
        schemas,
        dict_files,
        custom_dicts,
        custom_punct_rules,
        custom_lua_scripts,
        shi_emoji,
        shi_emoji_installed,
    }
}

/// 仅保存前端外观与专属应用规则补丁（Windows: weasel.custom.yaml，macOS: squirrel.custom.yaml，Linux: fcitx5.custom.yaml / fcitx5.yaml），
/// 不触碰 user.yaml、default.custom.yaml 或任何方案的 *.custom.yaml（避免改皮肤时意外覆盖万象等方案的开关/注音状态）
pub fn save_weasel_config(user_dir: &str, config: &UnifiedFullConfig) -> Result<(), String> {
    let u_path = Path::new(user_dir);
    if !u_path.exists() {
        fs::create_dir_all(u_path).map_err(|e| e.to_string())?;
    }

    let is_linux = cfg!(target_os = "linux") || user_dir.contains("fcitx5") || user_dir.contains("ibus");
    let is_macos = cfg!(target_os = "macos") || user_dir.contains("Library/Rime");

    // 读取原有 weasel.custom.yaml / squirrel.custom.yaml 中 RimeTune 未接管的未知 patch 键（如小狼毫 0.18+ / 鼠须管原生扩展选项），保存时无损保留
    let existing_host_path = if is_macos {
        u_path.join("squirrel.custom.yaml")
    } else {
        u_path.join("weasel.custom.yaml")
    };
    let mut preserved_host_entries: Vec<(String, serde_yaml::Value)> = Vec::new();
    if !is_linux && existing_host_path.exists() {
        if let Ok(raw) = fs::read_to_string(&existing_host_path) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&raw) {
                if let Some(patch_map) = val.get("patch").and_then(|p| p.as_mapping()) {
                    let managed_keys: std::collections::HashSet<&str> = [
                        "style/horizontal",
                        "style/candidate_list_layout",
                        "style/page_size",
                        "style/color_scheme",
                        "style/color_scheme_dark",
                        "style/font_face",
                        "style/font_point",
                        "style/comment_font_face",
                        "style/comment_font_point",
                        "style/label_font_face",
                        "style/label_font_point",
                        "style/layout/margin_x",
                        "style/layout/margin_y",
                        "style/layout/spacing",
                        "style/layout/candidate_spacing",
                        "style/layout/hilited_corner_radius",
                        "style/layout/round_corner",
                        "style/layout/corner_radius",
                        "style/layout/border_width",
                        "style/layout/border",
                        "style/layout/shadow_radius",
                        "style/corner_radius",
                        "style/hilited_corner_radius",
                        "style/border_width",
                        "style/border_height",
                        "style/line_spacing",
                        "style/margin_x",
                        "style/margin_y",
                        "style/spacing",
                        "style/candidate_spacing",
                        "style/shadow_radius",
                        "style/antialias_mode",
                        "style/label_format",
                        "style/mark_text",
                        "style/hover_type",
                        "style/paging_on_scroll",
                        "style/ascii_tip_follow_cursor",
                        "style/layout/shadow_offset_x",
                        "style/layout/shadow_offset_y",
                        "style/layout/hilite_padding_x",
                        "style/layout/hilite_padding_y",
                        "style/inline_preedit",
                        "style/display_tray_icon",
                        "show_notifications",
                        "global_ascii",
                        "style",
                        "app_options",
                        "preset_color_schemes",
                    ]
                    .into_iter()
                    .collect();

                    let managed_scheme_fields: std::collections::HashSet<&str> = [
                        "name",
                        "author",
                        "color_format",
                        "color_space",
                        "back_color",
                        "text_color",
                        "label_color",
                        "candidate_text_color",
                        "hilited_text_color",
                        "hilited_back_color",
                        "hilited_candidate_text_color",
                        "hilited_candidate_back_color",
                        "hilited_comment_text_color",
                        "hilited_mark_color",
                        "shadow_color",
                        "border_color",
                        "comment_text_color",
                    ]
                    .into_iter()
                    .collect();
                    let active_scheme_ids: std::collections::HashSet<&str> = config
                        .preset_schemes
                        .iter()
                        .map(|s| s.id.as_str())
                        .collect();

                    for (k, v) in patch_map {
                        let Some(ks) = k.as_str() else { continue };
                        if let Some(rest) = ks.strip_prefix("preset_color_schemes/") {
                            let parts: Vec<&str> = rest.split('/').collect();
                            if parts.len() >= 2
                                && active_scheme_ids.contains(parts[0])
                                && !managed_scheme_fields.contains(parts[1])
                            {
                                preserved_host_entries.push((ks.to_string(), v.clone()));
                            }
                            continue;
                        }
                        if managed_keys.contains(ks) || ks.starts_with("app_options/") {
                            continue;
                        }
                        preserved_host_entries.push((ks.to_string(), v.clone()));
                    }
                }
            }
        }
    }

    // 1. 保存 weasel.custom.yaml / squirrel.custom.yaml
    let mut weasel_yaml = String::new();
    weasel_yaml.push_str("# RimeTune 生成的定制外观与应用补丁\n");
    weasel_yaml.push_str("patch:\n");
    weasel_yaml.push_str("  # 外观样式定制\n");
    weasel_yaml.push_str(&format!("  \"style/horizontal\": {}\n", config.style.horizontal));
    if is_macos {
        // 新版 macOS 鼠须管 (Squirrel 0.16 / 1.0+) 已废弃 style/horizontal，改用 style/candidate_list_layout (linear=横排, stacked=竖排)
        weasel_yaml.push_str(&format!(
            "  \"style/candidate_list_layout\": {}\n",
            if config.style.horizontal { "linear" } else { "stacked" }
        ));
    }
    weasel_yaml.push_str(&format!("  \"style/page_size\": {}\n", config.style.page_size));
    weasel_yaml.push_str(&format!("  \"style/color_scheme\": \"{}\"\n", yaml_escape_str(&config.style.color_scheme)));
    // 在 macOS 鼠须管下，若系统处于深色模式或自动切换外观，会读取 style/color_scheme_dark；
    // 若其仍为默认占位值 "nord"（鼠须管原生未内置）或为空，则同步为当前选中的皮肤，避免切深色后回退为黑白原生主题。
    let effective_dark_scheme: Option<String> = if is_macos {
        match &config.style.color_scheme_dark {
            Some(dark) if !dark.trim().is_empty() && !(dark == "nord" && config.style.color_scheme != "nord") => {
                Some(dark.clone())
            }
            _ => Some(config.style.color_scheme.clone()),
        }
    } else {
        config.style.color_scheme_dark.clone()
    };
    if let Some(dark) = &effective_dark_scheme {
        weasel_yaml.push_str(&format!("  \"style/color_scheme_dark\": \"{}\"\n", yaml_escape_str(dark)));
    }
    let normalize_macos_font_face = |font: &str| -> String {
        let trimmed = font.trim();
        match trimmed {
            "霞鹜文楷" => "LXGW WenKai".to_string(),
            "霞鹜文楷屏幕阅读版" => "LXGW WenKai Screen".to_string(),
            "思源黑体" | "思源黑体 CN" => "Source Han Sans SC".to_string(),
            "思源宋体" | "思源宋体 CN" => "Source Han Serif SC".to_string(),
            "苹方" | "苹方-简" => "PingFang SC".to_string(),
            "冬青黑体简体中文" => "Hiragino Sans GB".to_string(),
            "华文楷体" => "STKaiti".to_string(),
            "华文宋体" => "STSong".to_string(),
            "华文黑体" => "STHeiti".to_string(),
            "华文仿宋" => "STFangsong".to_string(),
            _ => trimmed.to_string(),
        }
    };

    let effective_font_face = if is_macos {
        normalize_macos_font_face(&config.style.font_face)
    } else {
        config.style.font_face.clone()
    };
    weasel_yaml.push_str(&format!("  \"style/font_face\": \"{}\"\n", yaml_escape_str(&effective_font_face)));
    weasel_yaml.push_str(&format!("  \"style/font_point\": {}\n", config.style.font_point));
    if let Some(cf) = &config.style.comment_font_face {
        if !cf.trim().is_empty() {
            let eff_cf = if is_macos { normalize_macos_font_face(cf) } else { cf.trim().to_string() };
            weasel_yaml.push_str(&format!("  \"style/comment_font_face\": \"{}\"\n", yaml_escape_str(&eff_cf)));
        }
    }
    if let Some(cp) = config.style.comment_font_point {
        weasel_yaml.push_str(&format!("  \"style/comment_font_point\": {}\n", cp));
    }
    if let Some(lf) = &config.style.label_font_face {
        if !lf.trim().is_empty() {
            let eff_lf = if is_macos { normalize_macos_font_face(lf) } else { lf.trim().to_string() };
            weasel_yaml.push_str(&format!("  \"style/label_font_face\": \"{}\"\n", yaml_escape_str(&eff_lf)));
        }
    }
    if let Some(lp) = config.style.label_font_point {
        weasel_yaml.push_str(&format!("  \"style/label_font_point\": {}\n", lp));
    }

    if is_macos {
        // macOS 鼠须管 (Squirrel) 原生布局键名：
        // - border_width / border_height 对应窗口水平/垂直内边距 (margin_x / margin_y)，而非边框描边宽度
        // - line_spacing 控制竖排候选词行距，candidate_spacing 控制横排候选词间距
        weasel_yaml.push_str(&format!("  \"style/corner_radius\": {}\n", config.style.corner_radius));
        weasel_yaml.push_str(&format!("  \"style/hilited_corner_radius\": {}\n", config.style.hilited_corner_radius));
        weasel_yaml.push_str(&format!("  \"style/border_width\": {}\n", config.style.margin_x));
        weasel_yaml.push_str(&format!("  \"style/border_height\": {}\n", config.style.margin_y));
        weasel_yaml.push_str(&format!("  \"style/spacing\": {}\n", config.style.spacing));
        weasel_yaml.push_str(&format!("  \"style/line_spacing\": {}\n", config.style.candidate_spacing));
        weasel_yaml.push_str(&format!("  \"style/candidate_spacing\": {}\n", config.style.candidate_spacing));
        weasel_yaml.push_str(&format!("  \"style/inline_preedit\": {}\n", config.style.inline_preedit));
    } else {
        // 小狼毫原生 layout 节点核心规范（内核布局管理器真正读取的路径）
        weasel_yaml.push_str(&format!("  \"style/layout/margin_x\": {}\n", config.style.margin_x));
        weasel_yaml.push_str(&format!("  \"style/layout/margin_y\": {}\n", config.style.margin_y));
        weasel_yaml.push_str(&format!("  \"style/layout/spacing\": {}\n", config.style.spacing));
        weasel_yaml.push_str(&format!("  \"style/layout/candidate_spacing\": {}\n", config.style.candidate_spacing));
        weasel_yaml.push_str(&format!("  \"style/layout/hilited_corner_radius\": {}\n", config.style.hilited_corner_radius));
        weasel_yaml.push_str(&format!("  \"style/layout/round_corner\": {}\n", config.style.hilited_corner_radius));
        weasel_yaml.push_str(&format!("  \"style/layout/corner_radius\": {}\n", config.style.corner_radius));
        weasel_yaml.push_str(&format!("  \"style/layout/border_width\": {}\n", config.style.border_width));
        weasel_yaml.push_str(&format!("  \"style/layout/border\": {}\n", config.style.border_width));
        weasel_yaml.push_str(&format!("  \"style/layout/shadow_radius\": {}\n", config.style.shadow_radius));

        // 同时补充顶层 flat 别名（兼容各种小狼毫版本）
        weasel_yaml.push_str(&format!("  \"style/corner_radius\": {}\n", config.style.corner_radius));
        weasel_yaml.push_str(&format!("  \"style/hilited_corner_radius\": {}\n", config.style.hilited_corner_radius));
        weasel_yaml.push_str(&format!("  \"style/border_width\": {}\n", config.style.border_width));
        weasel_yaml.push_str(&format!("  \"style/margin_x\": {}\n", config.style.margin_x));
        weasel_yaml.push_str(&format!("  \"style/margin_y\": {}\n", config.style.margin_y));
        weasel_yaml.push_str(&format!("  \"style/spacing\": {}\n", config.style.spacing));
        weasel_yaml.push_str(&format!("  \"style/candidate_spacing\": {}\n", config.style.candidate_spacing));
        weasel_yaml.push_str(&format!("  \"style/shadow_radius\": {}\n", config.style.shadow_radius));
        weasel_yaml.push_str(&format!("  \"style/inline_preedit\": {}\n", config.style.inline_preedit));
        if let Some(ref am) = config.style.antialias_mode {
            if !am.trim().is_empty() {
                weasel_yaml.push_str(&format!("  \"style/antialias_mode\": \"{}\"\n", yaml_escape_str(am.trim())));
            }
        }
        if let Some(ref lf) = config.style.label_format {
            weasel_yaml.push_str(&format!("  \"style/label_format\": \"{}\"\n", yaml_escape_str(lf)));
        }
        if let Some(ref mt) = config.style.mark_text {
            weasel_yaml.push_str(&format!("  \"style/mark_text\": \"{}\"\n", yaml_escape_str(mt)));
        }
        if let Some(ref ht) = config.style.hover_type {
            if !ht.trim().is_empty() {
                weasel_yaml.push_str(&format!("  \"style/hover_type\": \"{}\"\n", yaml_escape_str(ht.trim())));
            }
        }
        if let Some(pos) = config.style.paging_on_scroll {
            weasel_yaml.push_str(&format!("  \"style/paging_on_scroll\": {}\n", pos));
        }
        if let Some(atfc) = config.style.ascii_tip_follow_cursor {
            weasel_yaml.push_str(&format!("  \"style/ascii_tip_follow_cursor\": {}\n", atfc));
        }
        if let Some(ox) = config.style.shadow_offset_x {
            weasel_yaml.push_str(&format!("  \"style/layout/shadow_offset_x\": {}\n", ox));
        }
        if let Some(oy) = config.style.shadow_offset_y {
            weasel_yaml.push_str(&format!("  \"style/layout/shadow_offset_y\": {}\n", oy));
        }
        if let Some(px) = config.style.hilite_padding_x {
            weasel_yaml.push_str(&format!("  \"style/layout/hilite_padding_x\": {}\n", px));
        }
        if let Some(py) = config.style.hilite_padding_y {
            weasel_yaml.push_str(&format!("  \"style/layout/hilite_padding_y\": {}\n", py));
        }
    }

    weasel_yaml.push_str("\n  # 系统集成设置\n");
    weasel_yaml.push_str(&format!("  \"style/display_tray_icon\": {}\n", config.style.display_tray_icon));
    weasel_yaml.push_str(&format!("  \"show_notifications\": {}\n", config.style.show_notifications));
    weasel_yaml.push_str(&format!("  \"global_ascii\": {}\n", config.style.global_ascii));

    weasel_yaml.push_str("\n  # 特定应用专属行为 (app_options)\n");
    for app in &config.app_options {
        let name = app.app_name.trim();
        if !name.is_empty() {
            let escaped_name = yaml_escape_str(name);
            weasel_yaml.push_str(&format!("  \"app_options/{}/ascii_mode\": {}\n", escaped_name, app.ascii_mode));
            if is_macos {
                // macOS 鼠须管 (Squirrel)：仅在与全局 style/inline_preedit 不同时写入原生 no_inline / inline 覆写
                if !app.inline_preedit && config.style.inline_preedit {
                    weasel_yaml.push_str(&format!("  \"app_options/{}/no_inline\": true\n", escaped_name));
                } else if app.inline_preedit && !config.style.inline_preedit {
                    weasel_yaml.push_str(&format!("  \"app_options/{}/inline\": true\n", escaped_name));
                }
            } else {
                // Windows 小狼毫 (Weasel)：
                // 1) 与全局 style/inline_preedit 一致时不写冗余键，直接继承全局设置；
                // 2) 当全局 style/inline_preedit 为 false 时，绝不写入 app_options/*/inline_preedit: true，
                //    否则小狼毫 TSF 不会在光标处渲染、而候选框又以为已行内渲染而隐藏顶部拼音，导致两处都不显示字母！
                if !app.inline_preedit && config.style.inline_preedit {
                    weasel_yaml.push_str(&format!("  \"app_options/{}/inline_preedit\": false\n", escaped_name));
                }
            }
        }
    }

    // 保存配色方案：包括所有用户新增的自定义皮肤方案、被微调修改过的预设皮肤方案，
    // 以及在 macOS 鼠须管下当前正在使用的浅色/深色皮肤定义（确保 squirrel.custom.yaml 自包含，绝不因系统切深色或原生未内置而回退黑白）
    let default_schemes = load_preset_color_schemes(user_dir);
    let mut schemes_to_save: Vec<&ColorSchemeItem> = Vec::new();

    for s in &config.preset_schemes {
        let is_custom = !default_schemes.iter().any(|d| d.id == s.id);
        let is_modified = is_scheme_modified(s, &default_schemes);
        let is_active_on_macos = is_macos
            && (s.id == config.style.color_scheme
                || effective_dark_scheme.as_deref() == Some(s.id.as_str()));
        if is_custom || is_modified || is_active_on_macos {
            if !schemes_to_save.iter().any(|existing| existing.id == s.id) {
                schemes_to_save.push(s);
            }
        }
    }

    if !schemes_to_save.is_empty() {
        weasel_yaml.push_str("\n  # 配色方案定义（用户自定义皮肤与调色覆写）\n");
        for curr in schemes_to_save {
            let sid = yaml_escape_str(&curr.id);
            // macOS 鼠须管 (Squirrel) 原生严格按 ABGR (0xBBGGRR / 0xAABBGGRR) 解析色值，
            // 不支持小狼毫专属的 color_format: argb / rgba，因此 macOS 下强制转换为标准 ABGR 输出，避免红蓝反转！
            let fmt = if is_macos { Some("abgr") } else { curr.color_format.as_deref() };
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/name\": \"{}\"\n", sid, yaml_escape_str(&curr.name)));
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/author\": \"{}\"\n", sid, yaml_escape_str(&curr.author)));
            if is_macos {
                // 强制使用标准 sRGB 色彩空间，避免 macOS 广色域 P3 或虚拟机色彩配置导致绿色/高饱和色发亮发嫩
                weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/color_space\": srgb\n", sid));
            }
            if let Some(f) = fmt {
                if f.to_ascii_lowercase() != "abgr" {
                    weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/color_format\": {}\n", sid, f));
                }
            }
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/back_color\": {}\n", sid, to_weasel_hex_formatted(&curr.back_color, fmt)));
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/text_color\": {}\n", sid, to_weasel_hex_formatted(&curr.text_color, fmt)));
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/label_color\": {}\n", sid, to_weasel_hex_formatted(&curr.label_color, fmt)));
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/candidate_text_color\": {}\n", sid, to_weasel_hex_formatted(&curr.candidate_text_color, fmt)));
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/hilited_text_color\": {}\n", sid, to_weasel_hex_formatted(&curr.hilited_text_color, fmt)));
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/hilited_back_color\": {}\n", sid, to_weasel_hex_formatted(&curr.hilited_back_color, fmt)));

            if let Some(ref h_cand_back) = curr.hilited_candidate_back_color {
                weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/hilited_candidate_back_color\": {}\n", sid, to_weasel_hex_formatted(h_cand_back, fmt)));
            }

            if let Some(ref h_cand_text) = curr.hilited_candidate_text_color {
                weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/hilited_candidate_text_color\": {}\n", sid, to_weasel_hex_formatted(h_cand_text, fmt)));
            }

            if let Some(ref h_comment) = curr.hilited_comment_text_color {
                weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/hilited_comment_text_color\": {}\n", sid, to_weasel_hex_formatted(h_comment, fmt)));
            }

            if let Some(ref h_mark) = curr.hilited_mark_color {
                weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/hilited_mark_color\": {}\n", sid, to_weasel_hex_formatted(h_mark, fmt)));
            }

            if let Some(ref shadow) = curr.shadow_color {
                weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/shadow_color\": {}\n", sid, to_weasel_hex_formatted(shadow, fmt)));
            }

            // macOS 鼠须管中 border_color 会填充整个 border_width × border_height 内边距区域（而非 1px 描边线）；
            // 若直接写入深色 border_color 且用户设置了较大 margin_x/margin_y，会变成一圈极粗的实心色块边框，
            // 因此 macOS 下将 border_color 与 back_color 保持一致，使 margin_x/margin_y 呈现为纯净窗口内边距。
            let effective_border_color = if is_macos { &curr.back_color } else { &curr.border_color };
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/border_color\": {}\n", sid, to_weasel_hex_formatted(effective_border_color, fmt)));
            weasel_yaml.push_str(&format!("  \"preset_color_schemes/{}/comment_text_color\": {}\n", sid, to_weasel_hex_formatted(&curr.comment_text_color, fmt)));
        }
    }

    if !preserved_host_entries.is_empty() {
        weasel_yaml.push_str("\n  # 保留原配置文件中的其他自定义设置（如小狼毫 0.18+ / 鼠须管原生扩展选项）\n");
        for (pk, pv) in preserved_host_entries {
            let mut single = serde_yaml::Mapping::new();
            single.insert(serde_yaml::Value::String(pk), pv);
            if let Ok(rendered) = serde_yaml::to_string(&serde_yaml::Value::Mapping(single)) {
                for line in rendered.lines() {
                    if line == "---" || line == "..." || line.trim().is_empty() {
                        continue;
                    }
                    weasel_yaml.push_str("  ");
                    weasel_yaml.push_str(line);
                    weasel_yaml.push('\n');
                }
            }
        }
    }

    if is_macos {
        validate_yaml(&weasel_yaml, "squirrel.custom.yaml")?;
        fs::write(u_path.join("squirrel.custom.yaml"), &weasel_yaml)
            .map_err(|e| format!("写入 squirrel.custom.yaml 失败: {}", e))?;
    } else if is_linux {
        // 在 Linux 环境下清理可能残留的历史 weasel.custom.yaml，并写入 fcitx5.custom.yaml 与 fcitx5.yaml
        if u_path.join("weasel.custom.yaml").exists() {
            let _ = fs::remove_file(u_path.join("weasel.custom.yaml"));
        }

        // 1. 生成 fcitx5.custom.yaml 补丁
        let mut fcitx5_custom_yaml = String::new();
        fcitx5_custom_yaml.push_str("# RimeTune 生成的 Fcitx5 特定应用专属行为补丁\n");
        fcitx5_custom_yaml.push_str("patch:\n");
        for app in &config.app_options {
            let name = app.app_name.trim();
            if !name.is_empty() {
                let clean_name = name.strip_suffix(".exe").unwrap_or(name);
                let escaped_name = yaml_escape_str(clean_name);
                fcitx5_custom_yaml.push_str(&format!("  \"app_options/{}/ascii_mode\": {}\n", escaped_name, app.ascii_mode));
                fcitx5_custom_yaml.push_str(&format!("  \"app_options/{}/inline_preedit\": {}\n", escaped_name, app.inline_preedit));
            }
        }
        let _ = fs::write(u_path.join("fcitx5.custom.yaml"), &fcitx5_custom_yaml);

        // 2. 同时生成 user_dir/fcitx5.yaml 与 build/fcitx5.yaml
        // fcitx5-rime 内部通过 api_->config_open("fcitx5") 直接读取映射
        let mut fcitx5_compiled = String::new();
        fcitx5_compiled.push_str("config_version: \"0.22\"\n");
        fcitx5_compiled.push_str("app_options:\n");
        for app in &config.app_options {
            let name = app.app_name.trim();
            if !name.is_empty() {
                let clean_name = name.strip_suffix(".exe").unwrap_or(name);
                let escaped_name = yaml_escape_str(clean_name);
                fcitx5_compiled.push_str(&format!("  \"{}\":\n", escaped_name));
                fcitx5_compiled.push_str(&format!("    ascii_mode: {}\n", app.ascii_mode));
                fcitx5_compiled.push_str(&format!("    inline_preedit: {}\n", app.inline_preedit));
            }
        }
        let _ = fs::write(u_path.join("fcitx5.yaml"), &fcitx5_compiled);
        let build_dir = u_path.join("build");
        let _ = fs::create_dir_all(&build_dir);
        let _ = fs::write(build_dir.join("fcitx5.yaml"), &fcitx5_compiled);
    } else {
        validate_yaml(&weasel_yaml, "weasel.custom.yaml")?;
        fs::write(u_path.join("weasel.custom.yaml"), &weasel_yaml)
            .map_err(|e| format!("写入 weasel.custom.yaml 失败: {}", e))?;
    }

    // 同步更新 default.custom.yaml（若已存在则更新，否则插入）及已启用方案 *.custom.yaml 中已有的 menu/page_size
    // （Rime 引擎实际读取 menu/page_size，仅写 weasel.custom.yaml / squirrel.custom.yaml 的 style/page_size 不生效；
    //   若方案补丁未显式覆写 menu/page_size，则自动继承 default.custom.yaml，避免无谓改动用户方案补丁）
    let sync_menu_page_size = |path: &Path, page_size: u32, insert_if_missing: bool| {
        if !path.exists() {
            return;
        }
        let Ok(content) = fs::read_to_string(path) else {
            return;
        };
        let target_line = format!("  \"menu/page_size\": {}", page_size);
        let mut updated = false;
        let mut changed = false;
        let mut out_lines: Vec<String> = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("\"menu/page_size\":") || trimmed.starts_with("menu/page_size:") {
                if !updated {
                    if line != target_line {
                        changed = true;
                    }
                    out_lines.push(target_line.clone());
                    updated = true;
                } else {
                    changed = true;
                }
            } else {
                out_lines.push(line.to_string());
                if insert_if_missing && !updated && trimmed == "patch:" {
                    out_lines.push(target_line.clone());
                    updated = true;
                    changed = true;
                }
            }
        }
        if updated && changed {
            let mut next = out_lines.join("\n");
            if content.ends_with('\n') {
                next.push('\n');
            }
            if validate_yaml(&next, &path.to_string_lossy()).is_ok() {
                let _ = fs::write(path, next);
            }
        }
    };

    sync_menu_page_size(&u_path.join("default.custom.yaml"), config.style.page_size, true);
    for s in &config.schemas {
        if s.enabled {
            sync_menu_page_size(&u_path.join(format!("{}.custom.yaml", s.id)), config.style.page_size, false);
        }
    }
    Ok(())
}

pub fn save_unified_config(user_dir: &str, config: UnifiedFullConfig) -> Result<(), String> {
    let u_path = Path::new(user_dir);
    if !u_path.exists() {
        fs::create_dir_all(u_path).map_err(|e| e.to_string())?;
    }

    // 0. 同步维护 user.yaml 运行时状态，确保切换即刻真实生效
    let primary_schema_id = config.schemas.iter()
        .find(|s| s.enabled && s.id != "radical_pinyin" && s.id != "wanxiang_reverse")
        .map(|s| s.id.as_str());
    update_user_yaml_options(user_dir, &config.rime_ice_toggles, primary_schema_id);

    // 1. 保存平台前端配置（weasel.custom.yaml / squirrel.custom.yaml / fcitx5.custom.yaml）
    save_weasel_config(user_dir, &config)?;

    let is_linux = cfg!(target_os = "linux") || user_dir.contains("fcitx5") || user_dir.contains("ibus");

    // 持久化自定义标点映射、自定义 Lua 挂载元数据与诗Emoji偏好，避免保存部署时丢失
    {
        let mut meta = load_custom_patches_meta(user_dir);
        meta.punct_rules = config.custom_punct_rules.clone();
        meta.lua_scripts.clear();
        for s in &config.custom_lua_scripts {
            if let Ok(stem) = sanitize_lua_script_name(&s.name) {
                meta.lua_scripts.insert(
                    stem,
                    CustomLuaMeta {
                        component_type: normalize_lua_component_type(&s.component_type),
                        enabled: s.enabled,
                        description: s.description.clone(),
                    },
                );
            }
        }
        meta.shi_emoji = Some(config.shi_emoji.clone());
        let _ = save_custom_patches_meta(user_dir, &meta);
    }

    let shi_emoji_installed = u_path.join("lua").join("shi_emoji").join("filter.lua").exists();
    let shi_emoji_active = config.shi_emoji.enabled && shi_emoji_installed;
    let shi_emoji_schema_block = build_shi_emoji_schema_yaml_block(&config.shi_emoji, shi_emoji_active);
    let custom_punct_yaml_block = build_custom_punct_yaml_block(&config.custom_punct_rules);
    let custom_lua_yaml_block = build_custom_lua_yaml_block_with_options(
        &config.custom_lua_scripts,
        0,
        shi_emoji_active,
    );
    // 薄荷拼音自身占用 engine/translators/@before 0 挂载 custom_phrase，自定义 Lua 翻译器顺延至 @before 1 起，避免重复键
    let custom_lua_yaml_block_mint = build_custom_lua_yaml_block_with_options(
        &config.custom_lua_scripts,
        1,
        shi_emoji_active,
    );

    // 2. 保存 default.custom.yaml (输入方案与中英按键)
    let mut default_yaml = String::new();
    default_yaml.push_str("# RimeTune 生成的全局输入行为补丁\n");
    default_yaml.push_str("patch:\n");
    default_yaml.push_str(&format!("  \"menu/page_size\": {}\n", config.style.page_size));
    let mut active_schema_ids: Vec<String> = config
        .schemas
        .iter()
        .filter(|s| s.enabled && !is_helper_schema_id(&s.id))
        .filter(|s| {
            let p = u_path.join(format!("{}.schema.yaml", s.id));
            p.exists() || !config.schemas.iter().any(|o| u_path.join(format!("{}.schema.yaml", o.id)).exists())
        })
        .map(|s| s.id.clone())
        .collect();
    if active_schema_ids.is_empty() {
        let disk_schemas = scan_actual_installed_schemas(user_dir);
        if let Some(best_id) = pick_preferred_schema_id(&disk_schemas) {
            active_schema_ids.push(best_id);
        }
    }
    default_yaml.push_str("  schema_list:\n");
    for sid in &active_schema_ids {
        default_yaml.push_str(&format!("    - schema: {}\n", sid));
    }

    // 在 Linux 环境下，app_options 结构化写入 default.custom.yaml
    if is_linux && !config.app_options.is_empty() {
        default_yaml.push_str("\n  # 特定应用专属行为 (app_options)\n");
        for app in &config.app_options {
            let name = app.app_name.trim();
            if !name.is_empty() {
                let escaped_name = yaml_escape_str(name);
                default_yaml.push_str(&format!("  \"app_options/{}/ascii_mode\": {}\n", escaped_name, app.ascii_mode));
                default_yaml.push_str(&format!("  \"app_options/{}/inline_preedit\": {}\n", escaped_name, app.inline_preedit));
            }
        }
    }

    default_yaml.push_str("\n  # 中英文快捷切换 (ascii_composer)\n");
    default_yaml.push_str("  \"ascii_composer/switch_key\":\n");
    let caps_action = if config.key_bindings.caps_lock.trim().is_empty() {
        "clear"
    } else {
        config.key_bindings.caps_lock.as_str()
    };
    default_yaml.push_str(&format!("    Caps_Lock: {}\n", caps_action));
    default_yaml.push_str(&format!("    Shift_L: {}\n", config.key_bindings.shift_l));
    default_yaml.push_str(&format!("    Shift_R: {}\n", config.key_bindings.shift_r));
    default_yaml.push_str(&format!("    Control_L: {}\n", config.key_bindings.control_l));
    default_yaml.push_str(&format!("    Control_R: {}\n", config.key_bindings.control_r));
    default_yaml.push_str(&format!("  \"ascii_composer/good_old_caps_lock\": {}\n", config.key_bindings.good_old_caps_lock));

    // 2. 通用补丁片段准备：模糊音与翻页按键多选绑定
    let mut fuzzy_rules = Vec::new();
    if config.fuzzy_pinyin.z_zh {
        fuzzy_rules.push("derive/^([zcs])h/$1/");
        fuzzy_rules.push("derive/^([zcs])([^h])/$1h$2/");
    }
    if config.fuzzy_pinyin.l_n {
        fuzzy_rules.push("derive/^l/n/");
        fuzzy_rules.push("derive/^n/l/");
    }
    if config.fuzzy_pinyin.f_h {
        fuzzy_rules.push("derive/^f/h/");
        fuzzy_rules.push("derive/^h/f/");
    }
    if config.fuzzy_pinyin.l_r {
        fuzzy_rules.push("derive/^l/r/");
        fuzzy_rules.push("derive/^r/l/");
    }
    if config.fuzzy_pinyin.an_ang {
        fuzzy_rules.push("derive/an$/ang/");
        fuzzy_rules.push("derive/ang$/an/");
    }
    if config.fuzzy_pinyin.en_eng {
        fuzzy_rules.push("derive/en$/eng/");
        fuzzy_rules.push("derive/eng$/en/");
    }
    if config.fuzzy_pinyin.in_ing {
        fuzzy_rules.push("derive/in$/ing/");
        fuzzy_rules.push("derive/ing$/in/");
    }
    if config.fuzzy_pinyin.ian_iang {
        fuzzy_rules.push("derive/ian$/iang/");
        fuzzy_rules.push("derive/iang$/ian/");
    }
    if config.fuzzy_pinyin.uan_uang {
        fuzzy_rules.push("derive/uan$/uang/");
        fuzzy_rules.push("derive/uang$/uan/");
    }
    if config.fuzzy_pinyin.common_typos {
        fuzzy_rules.push("derive/([dtngkhrzcs])o(u|ng)$/$1o/");
        fuzzy_rules.push("derive/ong$/on/");
        fuzzy_rules.push("derive/uen$/un/");
    }

    let mut fuzzy_yaml_block = String::new();
    if !fuzzy_rules.is_empty() {
        fuzzy_yaml_block.push_str("\n  # 拼音运算与模糊音补丁\n");
        fuzzy_yaml_block.push_str("  \"speller/algebra/+\":\n");
        for r in fuzzy_rules {
            fuzzy_yaml_block.push_str(&format!("    - \"{}\"\n", r));
        }
    }

    let has_bracket = config.key_bindings.page_up_down_keys.contains(&"bracket".to_string());
    let mut page_keys_yaml_block = String::new();
    page_keys_yaml_block.push_str("\n  # 全局翻页按键控制\n");
    if has_bracket {
        page_keys_yaml_block.push_str("  \"key_binder/select_first_character\": \"\"\n");
        page_keys_yaml_block.push_str("  \"key_binder/select_last_character\": \"\"\n");
    } else {
        page_keys_yaml_block.push_str("  \"key_binder/select_first_character\": \"bracketleft\"\n");
        page_keys_yaml_block.push_str("  \"key_binder/select_last_character\": \"bracketright\"\n");
    }
    page_keys_yaml_block.push_str("  \"key_binder/bindings\":\n");
    page_keys_yaml_block.push_str("    - { when: composing, accept: Shift+Tab, send: Shift+Left }\n");
    page_keys_yaml_block.push_str("    - { when: composing, accept: Tab, send: Shift+Right }\n");
    page_keys_yaml_block.push_str("    - { when: composing, accept: Alt+Left, send: Shift+Left }\n");
    page_keys_yaml_block.push_str("    - { when: composing, accept: Alt+Right, send: Shift+Right }\n");
    page_keys_yaml_block.push_str("    - { when: always, toggle: ascii_punct, accept: \"Control+Shift+3\" }\n");
    page_keys_yaml_block.push_str("    - { when: always, toggle: ascii_punct, accept: \"Control+Shift+numbersign\" }\n");
    page_keys_yaml_block.push_str("    - { when: always, toggle: traditionalization, accept: \"Control+Shift+4\" }\n");
    page_keys_yaml_block.push_str("    - { when: always, toggle: traditionalization, accept: \"Control+Shift+dollar\" }\n");
    if config.key_bindings.page_up_down_keys.contains(&"comma_period".to_string()) {
        page_keys_yaml_block.push_str("    - { when: has_menu, accept: comma, send: Page_Up }\n");
        page_keys_yaml_block.push_str("    - { when: has_menu, accept: period, send: Page_Down }\n");
    }
    if config.key_bindings.page_up_down_keys.contains(&"minus_equal".to_string()) {
        page_keys_yaml_block.push_str("    - { when: has_menu, accept: minus, send: Page_Up }\n");
        page_keys_yaml_block.push_str("    - { when: has_menu, accept: equal, send: Page_Down }\n");
    }
    if has_bracket {
        page_keys_yaml_block.push_str("    - { when: has_menu, accept: bracketleft, send: Page_Up }\n");
        page_keys_yaml_block.push_str("    - { when: has_menu, accept: bracketright, send: Page_Down }\n");
    }

    // 打字统计采集滤镜补丁
    if config.rime_ice_toggles.enable_typing_stats {
        let _ = ensure_input_stats_lua_installed(user_dir);
    }
    let stats_filter_block = if config.rime_ice_toggles.enable_typing_stats {
        "\n  # 打字统计采集滤镜 (input_stats.lua)\n  \"engine/filters/@before 0\": lua_filter@*input_stats\n"
    } else {
        ""
    };

    default_yaml.push_str("\n  # 方案选单切换快捷键 (switcher/hotkeys)\n");
    if config.key_bindings.switcher_hotkeys.is_empty() {
        // 显式写入空数组，覆盖 default.yaml 内置默认快捷键（真正实现不设置任何方案选单热键）
        default_yaml.push_str("  \"switcher/hotkeys\": []\n");
    } else {
        default_yaml.push_str("  \"switcher/hotkeys\":\n");
        let mut written = std::collections::HashSet::new();
        for hk in &config.key_bindings.switcher_hotkeys {
            if written.insert(hk.clone()) {
                default_yaml.push_str(&format!("    - \"{}\"\n", hk));
            }
            if hk == "Control+Shift+grave" {
                if written.insert("Control+asciitilde".to_string()) {
                    default_yaml.push_str("    - \"Control+asciitilde\"\n");
                }
                if written.insert("Control+Shift+asciitilde".to_string()) {
                    default_yaml.push_str("    - \"Control+Shift+asciitilde\"\n");
                }
            }
        }
    }

    // 全局翻页按键绑定注入 default.custom.yaml
    if !page_keys_yaml_block.is_empty() {
        default_yaml.push_str(&page_keys_yaml_block);
    }
    if shi_emoji_active && normalize_shi_emoji_default_state(&config.shi_emoji.default_state) == "remember" {
        default_yaml.push_str("\n  # 记住诗Emoji 总开关状态（未设置 reset 时由 switcher 记忆）\n");
        default_yaml.push_str("  \"switcher/save_options/+\":\n");
        default_yaml.push_str("    - shi_emoji\n");
    }
    default_yaml.push_str(&custom_punct_yaml_block);

    validate_yaml(&default_yaml, "default.custom.yaml")?;
    fs::write(u_path.join("default.custom.yaml"), default_yaml)
        .map_err(|e| format!("写入 default.custom.yaml 失败: {}", e))?;

    // 4. 针对各大拼音方案分别生成专属定制补丁（基于真实的 schema switch 索引生成并严格排重，杜绝 YAML 重复键）
    let append_switch_resets = |yaml: &mut String, resets: &std::collections::BTreeMap<usize, u64>| {
        if !resets.is_empty() {
            yaml.push_str("  # 原生状态重置补丁 (switches)\n");
            for (idx, num_val) in resets {
                yaml.push_str(&format!("  \"switches/@{}/reset\": {}\n", idx, num_val));
            }
        }
    };

    // 同步 rime_ice.dict.yaml 中的词库与字表挂载项
    let sync_rime_ice_dict_tables = |u_dir: &str, toggles: &RimeIceToggles| {
        let p = Path::new(u_dir);
        let dict_path = p.join("rime_ice.dict.yaml");
        if !dict_path.exists() {
            return;
        }
        let table_states = [
            ("cn_dicts/41448", toggles.dict_large_char),
            ("cn_dicts/base", toggles.dict_base),
            ("cn_dicts/ext", toggles.dict_ext),
            ("cn_dicts/tencent", toggles.dict_tencent),
            ("cn_dicts/others", toggles.dict_others),
        ];
        for &(tbl, enabled) in &table_states {
            let _ = toggle_table_in_file(&dict_path, tbl, enabled);
        }
        let build_dir = p.join("build");
        let _ = fs::remove_file(build_dir.join("rime_ice.table.bin"));
        let _ = fs::remove_file(build_dir.join("rime_ice.reverse.bin"));
    };

    // 格式化 Octagram 上下文语言模型补丁
    let format_grammar_block = |enable: bool, raw_model: &str, max_l: u32, min_l: u32, is_wx_schema: bool| -> String {
        let mut s = String::new();
        if enable {
            let is_wanxiang = is_wx_schema || raw_model.contains("wanxiang");
            let model = if !raw_model.trim().is_empty() {
                raw_model.trim()
            } else if is_wanxiang {
                "wanxiang-lts-zh-hans"
            } else {
                "zh-hans-t-essay-bgw"
            };
            let max_len = if max_l > 0 { max_l } else if is_wanxiang { 6 } else { 5 };
            let min_len = if min_l > 0 {
                // 万象方案下若仍为旧默认值 3 且使用万象模型，优先对齐万象官方 2 以覆盖二字词上下文预测
                if is_wx_schema && is_wanxiang && min_l == 3 { 2 } else { min_l }
            } else if is_wanxiang && !is_wx_schema {
                3
            } else {
                2
            };

            if is_wanxiang {
                s.push_str("\n  # Octagram 上下文语言模型补丁 (对齐万象官方调优参数)\n");
                s.push_str(&format!("  \"grammar/language\": \"{}\"\n", yaml_escape_str(model)));
                s.push_str(&format!("  \"grammar/collocation_max_length\": {}\n", max_len));
                s.push_str(&format!("  \"grammar/collocation_min_length\": {}\n", min_len));
                s.push_str("  \"grammar/collocation_penalty\": -14\n");
                s.push_str("  \"grammar/non_collocation_penalty\": -6\n");
                s.push_str("  \"grammar/weak_collocation_penalty\": -100\n");
                s.push_str(&format!("  \"grammar/rear_penalty\": {}\n", if is_wx_schema { -18 } else { -20 }));
                s.push_str("  \"translator/contextual_suggestions\": false\n");
                s.push_str("  \"translator/max_homophones\": 8\n");
            } else {
                s.push_str("\n  # Octagram 上下文语言模型补丁\n");
                s.push_str(&format!("  \"grammar/language\": \"{}\"\n", yaml_escape_str(model)));
                s.push_str(&format!("  \"grammar/collocation_max_length\": {}\n", max_len));
                s.push_str(&format!("  \"grammar/collocation_min_length\": {}\n", min_len));
                s.push_str("  \"translator/contextual_suggestions\": true\n");
            }
        } else {
            s.push_str("\n  # 禁用 Octagram 语言模型\n");
            s.push_str("  \"grammar/language\": ~\n");
            s.push_str("  \"translator/contextual_suggestions\": false\n");
        }
        s
    };

    // A. 雾凇拼音 (rime_ice 与所有双拼变体方案)
    let is_ice_family = |id: &str| -> bool {
        id == "rime_ice" ||
        (
            !id.starts_with("rime_frost_") && !id.starts_with("rime_mint_") && !id.starts_with("wanxiang")
            && (
                id.starts_with("double_pinyin") || id.contains("double_pinyin")
                || id.contains("flypy") || id.contains("mspy") || id.contains("ziguang") || id.contains("sogou") || id.contains("jiajia")
            )
        )
    };
    let ice_schema_path = u_path.join("rime_ice.schema.yaml");
    let is_ice_active = ice_schema_path.exists() || config.schemas.iter().any(|s| s.enabled && is_ice_family(&s.id));
    if is_ice_active || !u_path.join("default.custom.yaml").exists() {
        // 同步雾凇词库核心挂载项
        sync_rime_ice_dict_tables(user_dir, &config.rime_ice_toggles);

        // 雾凇拼音词库无损外挂清单维护
        let mounted_custom_dicts: Vec<&CustomDictItem> = config.custom_dicts.iter().filter(|d| d.enabled).collect();
        let has_custom_dicts = !mounted_custom_dicts.is_empty();

        if has_custom_dicts {
            let mut ext_yaml = String::new();
            ext_yaml.push_str("# Rime dictionary\n# encoding: utf-8\n# 由 WeaselTune 自动生成的雾凇扩展词典挂载清单\n---\n");
            ext_yaml.push_str("name: rime_ice.extended\nversion: \"1.0\"\nsort: by_weight\nuse_preset_vocabulary: true\nimport_tables:\n");

            let core_tables: [(&str, bool); 6] = [
                ("cn_dicts/8105", true),
                ("cn_dicts/41448", config.rime_ice_toggles.dict_large_char),
                ("cn_dicts/base", config.rime_ice_toggles.dict_base),
                ("cn_dicts/ext", config.rime_ice_toggles.dict_ext),
                ("cn_dicts/tencent", config.rime_ice_toggles.dict_tencent),
                ("cn_dicts/others", config.rime_ice_toggles.dict_others),
            ];

            for (tbl, enabled) in &core_tables {
                if *enabled {
                    ext_yaml.push_str(&format!("  - {}\n", tbl));
                } else {
                    ext_yaml.push_str(&format!("  # - {}\n", tbl));
                }
            }

            // 保留 rime_ice.dict.yaml 中用户挂载的其他非核心表（如搜狗细胞词库等）
            let mut other_tables: Vec<(String, bool)> = Vec::new();
            let ice_dict_path = u_path.join("rime_ice.dict.yaml");
            if ice_dict_path.exists() {
                if let Ok(c) = fs::read_to_string(&ice_dict_path) {
                    let mut in_import = false;
                    for line in c.lines() {
                        let trimmed = line.trim();
                        if trimmed == "import_tables:" {
                            in_import = true;
                            continue;
                        }
                        if in_import {
                            if (!trimmed.starts_with('-') && !trimmed.starts_with('#') && trimmed.contains(':')) || trimmed == "..." {
                                break;
                            }
                            if let Some((is_enabled, tbl, _)) = parse_import_table_line(line) {
                                if !tbl.contains("8105")
                                    && !tbl.contains("41448")
                                    && !tbl.ends_with("base")
                                    && !tbl.ends_with("ext")
                                    && !tbl.contains("tencent")
                                    && !tbl.ends_with("others")
                                    && !other_tables.iter().any(|(t, _)| t == &tbl)
                                {
                                    other_tables.push((tbl, is_enabled));
                                }
                            }
                        }
                    }
                }
            }

            for (tbl, enabled) in &other_tables {
                if *enabled {
                    ext_yaml.push_str(&format!("  - {}\n", tbl));
                } else {
                    ext_yaml.push_str(&format!("  # - {}\n", tbl));
                }
            }

            for cd in &mounted_custom_dicts {
                ext_yaml.push_str(&format!("  - {}\n", cd.name));
            }
            ext_yaml.push_str("...\n");

            let ext_path = u_path.join("rime_ice.extended.dict.yaml");
            let _ = fs::write(&ext_path, ext_yaml);

            let build_dir = u_path.join("build");
            let _ = fs::remove_file(build_dir.join("rime_ice.table.bin"));
            let _ = fs::remove_file(build_dir.join("rime_ice.reverse.bin"));
            let _ = fs::remove_file(build_dir.join("rime_ice.extended.table.bin"));
            let _ = fs::remove_file(build_dir.join("rime_ice.extended.reverse.bin"));
        } else {
            // 没有自定义词库时，若曾经存在 extended 文件，清理它并重置主词典
            let ext_path = u_path.join("rime_ice.extended.dict.yaml");
            if ext_path.exists() {
                let _ = fs::remove_file(ext_path);
            }
            let build_dir = u_path.join("build");
            let _ = fs::remove_file(build_dir.join("rime_ice.table.bin"));
            let _ = fs::remove_file(build_dir.join("rime_ice.reverse.bin"));
            let _ = fs::remove_file(build_dir.join("rime_ice.extended.table.bin"));
            let _ = fs::remove_file(build_dir.join("rime_ice.extended.reverse.bin"));
        }

        // 收集需要打补丁的雾凇家族方案 ID
        let mut ice_target_ids = Vec::new();
        ice_target_ids.push("rime_ice".to_string());
        for s in &config.schemas {
            if s.enabled && is_ice_family(&s.id) && !ice_target_ids.contains(&s.id) {
                ice_target_ids.push(s.id.clone());
            }
        }

        for target_id in &ice_target_ids {
            let mut rime_ice_yaml = String::new();
            rime_ice_yaml.push_str(&format!("# RimeTune 生成的雾凇方案专属功能补丁: {}\n", target_id));
            rime_ice_yaml.push_str("patch:\n");
            rime_ice_yaml.push_str(&format!("  \"menu/page_size\": {}\n", config.style.page_size));

            let mut resets = std::collections::BTreeMap::new();
            if let Some(i) = resolve_switch_index_for_schema(user_dir, target_id, "traditionalization") {
                resets.insert(i, if config.rime_ice_toggles.traditionalization { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, target_id, "full_shape") {
                resets.insert(i, if config.rime_ice_toggles.full_shape { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, target_id, "ascii_punct") {
                resets.insert(i, if config.rime_ice_toggles.ascii_punct { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, target_id, "search_single_char") {
                resets.insert(i, if config.rime_ice_toggles.search_single_char { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, target_id, "emoji") {
                resets.insert(i, if config.rime_ice_toggles.emoji { 1 } else { 0 });
            }
            let effective_c2j = config.rime_ice_toggles.dict_comment_chinese_to_japanese
                && !config.rime_ice_toggles.dict_comment_chinese_to_english;
            let effective_c2e = config.rime_ice_toggles.dict_comment_chinese_to_english;

            if let Some(i) = resolve_switch_index_for_schema(user_dir, target_id, "dict_comment") {
                let dc_val = if config.rime_ice_toggles.spelling_hints {
                    0
                } else if effective_c2e || effective_c2j || config.rime_ice_toggles.dict_comment_english_to_chinese {
                    1
                } else {
                    0
                };
                resets.insert(i, dc_val);
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, target_id, "dict_lang") {
                resets.insert(i, if effective_c2j { 1 } else { 0 });
            }
            append_switch_resets(&mut rime_ice_yaml, &resets);

            // 候选词排序、自动调频与特定编码置顶控制
            let is_dp = target_id.starts_with("double_pinyin");
            append_sorting_and_pin_patch(&mut rime_ice_yaml, &config.rime_ice_toggles, !is_dp, true);

            // 词典释义滤镜与候选词拼音互斥处理
            if config.rime_ice_toggles.spelling_hints {
                rime_ice_yaml.push_str("  \"translator/spelling_hints\": 8\n");
                rime_ice_yaml.push_str("  \"translator/always_show_comments\": true\n");
                rime_ice_yaml.push_str("  \"translator/keep_comments\": true\n");
                rime_ice_yaml.push_str("  dict_comment_filter:\n");
                rime_ice_yaml.push_str("    enable_chinese_to_english: false\n");
                rime_ice_yaml.push_str("    enable_chinese_to_japanese: false\n");
                rime_ice_yaml.push_str("    enable_english_to_chinese: false\n");
                rime_ice_yaml.push_str(&format!("    max_defs: {}\n", config.rime_ice_toggles.dict_comment_max_defs));
                rime_ice_yaml.push_str(&format!("    max_length: {}\n", config.rime_ice_toggles.dict_comment_max_length));
            } else {
                rime_ice_yaml.push_str("  \"translator/spelling_hints\": 0\n");
                rime_ice_yaml.push_str("  \"translator/always_show_comments\": false\n");
                rime_ice_yaml.push_str("  \"translator/keep_comments\": false\n");
                rime_ice_yaml.push_str("  # Lua 词典释义滤镜（中译英与中译日互斥）\n");
                rime_ice_yaml.push_str("  dict_comment_filter:\n");
                rime_ice_yaml.push_str(&format!("    enable_chinese_to_english: {}\n", effective_c2e));
                rime_ice_yaml.push_str(&format!("    enable_chinese_to_japanese: {}\n", effective_c2j));
                rime_ice_yaml.push_str(&format!("    enable_english_to_chinese: {}\n", config.rime_ice_toggles.dict_comment_english_to_chinese));
                rime_ice_yaml.push_str(&format!("    max_defs: {}\n", config.rime_ice_toggles.dict_comment_max_defs));
                rime_ice_yaml.push_str(&format!("    max_length: {}\n", config.rime_ice_toggles.dict_comment_max_length));
            }

            if target_id == "rime_ice" {
                rime_ice_yaml.push_str(&fuzzy_yaml_block);
            }
            rime_ice_yaml.push_str(&build_effective_page_keys_yaml_with_extras(
                user_dir,
                target_id,
                &config.key_bindings.page_up_down_keys,
                &[
                    ("always", "Control+e", "dict_comment"),
                    ("always", "Control+Shift+E", "dict_comment"),
                ],
            ));
            rime_ice_yaml.push_str(&custom_punct_yaml_block);
            rime_ice_yaml.push_str(stats_filter_block);
            rime_ice_yaml.push_str(&shi_emoji_schema_block);

            if has_custom_dicts {
                rime_ice_yaml.push_str("\n  # 词典挂载列表定制（指向扩展词库以实现无损外挂）\n");
                rime_ice_yaml.push_str("  \"translator/dictionary\": rime_ice.extended\n");
            } else {
                rime_ice_yaml.push_str("\n  # 词典挂载列表定制（默认核心词库）\n");
            }

            let grammar_block = format_grammar_block(
                config.rime_ice_toggles.enable_grammar,
                &config.rime_ice_toggles.grammar_model,
                config.rime_ice_toggles.grammar_collocation_max_length,
                config.rime_ice_toggles.grammar_collocation_min_length,
                false,
            );
            rime_ice_yaml.push_str(&grammar_block);

            if !config.rime_ice_toggles.enable_melt_eng {
                rime_ice_yaml.push_str("\n  # 禁用英文混输补全 (melt_eng)\n");
                rime_ice_yaml.push_str("  \"engine/translators\":\n");
                rime_ice_yaml.push_str("    - punct_translator\n");
                rime_ice_yaml.push_str("    - script_translator\n");
                rime_ice_yaml.push_str("    - lua_translator@*date_translator\n");
                rime_ice_yaml.push_str("    - lua_translator@*lunar\n");
                rime_ice_yaml.push_str("    - lua_translator@*uuid\n");
                rime_ice_yaml.push_str("    - table_translator@custom_phrase\n");
                rime_ice_yaml.push_str("    - table_translator@cn_en\n");
                rime_ice_yaml.push_str("    - table_translator@radical_lookup\n");
                rime_ice_yaml.push_str("    - lua_translator@*unicode\n");
                rime_ice_yaml.push_str("    - lua_translator@*number_translator\n");
                rime_ice_yaml.push_str("    - lua_translator@*calc_translator\n");
                rime_ice_yaml.push_str("    - lua_translator@*markdown_translator@markdown\n");
                rime_ice_yaml.push_str("    - lua_translator@*force_gc\n");
            }
            rime_ice_yaml.push_str(&custom_lua_yaml_block);
            if !config.rime_ice_toggles.enable_radical_pinyin {
                rime_ice_yaml.push_str("\n  # 禁用部件拆字反查 (radical_pinyin)\n");
                rime_ice_yaml.push_str("  \"recognizer/patterns/radical_lookup\": \"\"\n");
            }

            let patch_filename = format!("{}.custom.yaml", target_id);
            let _ = validate_yaml(&rime_ice_yaml, &patch_filename);
            let _ = fs::write(u_path.join(&patch_filename), &rime_ice_yaml);
        }
    }

    // B. 白霜拼音 (rime_frost / frost_pinyin 等所有白霜系方案)
    let frost_ids = [
        "rime_frost", "frost_pinyin", "frost",
        "rime_frost_double_pinyin", "rime_frost_double_pinyin_flypy",
        "rime_frost_double_pinyin_mspy", "rime_frost_double_pinyin_sogou",
        "rime_frost_double_pinyin_ziguang", "rime_frost_double_pinyin_abc",
        "rime_frost_moqi_single_xh", "rime_frost_t9", "rime_frost_wubi86"
    ];
    for frost_id in &frost_ids {
        let frost_schema = u_path.join(format!("{}.schema.yaml", frost_id));
        if frost_schema.exists() || config.schemas.iter().any(|s| s.enabled && s.id == *frost_id) {
            let mut frost_yaml = String::new();
            frost_yaml.push_str("# WeaselTune 生成的白霜拼音专属定制补丁\n");
            frost_yaml.push_str("patch:\n");
            frost_yaml.push_str(&format!("  \"menu/page_size\": {}\n", config.style.page_size));

            let mut resets = std::collections::BTreeMap::new();
            if let Some(i) = resolve_switch_index_for_schema(user_dir, frost_id, "traditionalization") {
                resets.insert(i, if config.rime_ice_toggles.traditionalization { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, frost_id, "full_shape") {
                resets.insert(i, if config.rime_ice_toggles.full_shape { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, frost_id, "ascii_punct") {
                resets.insert(i, if config.rime_ice_toggles.ascii_punct { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, frost_id, "emoji") {
                resets.insert(i, if config.rime_ice_toggles.emoji { 1 } else { 0 });
            }
            let ce_enabled = if config.rime_ice_toggles.spelling_hints { false } else { config.rime_ice_toggles.chinese_english };
            if let Some(i) = resolve_switch_index_for_schema(user_dir, frost_id, "chinese_english") {
                resets.insert(i, if ce_enabled { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, frost_id, "mars") {
                resets.insert(i, if config.rime_ice_toggles.mars { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, frost_id, "chaifen") {
                resets.insert(i, if config.rime_ice_toggles.chaifen { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, frost_id, "pin_cand") {
                resets.insert(i, if config.rime_ice_toggles.pin_cand { 1 } else { 0 });
            }
            append_switch_resets(&mut frost_yaml, &resets);

            append_sorting_and_pin_patch(&mut frost_yaml, &config.rime_ice_toggles, false, false);
            if config.rime_ice_toggles.spelling_hints {
                frost_yaml.push_str("  \"translator/spelling_hints\": 8\n");
                frost_yaml.push_str("  \"translator/always_show_comments\": true\n");
                frost_yaml.push_str("  \"translator/keep_comments\": true\n"); // 关键：允许 corrector.lua 保留拼音
            } else {
                frost_yaml.push_str("  \"translator/spelling_hints\": 0\n");
                frost_yaml.push_str("  \"translator/always_show_comments\": false\n");
                frost_yaml.push_str("  \"translator/keep_comments\": false\n");
            }

            frost_yaml.push_str(&fuzzy_yaml_block);
            frost_yaml.push_str(&build_effective_page_keys_yaml_with_extras(
                user_dir,
                frost_id,
                &config.key_bindings.page_up_down_keys,
                &[
                    ("always", "Control+e", "chinese_english"),
                    ("always", "Control+Shift+E", "chinese_english"),
                ],
            ));
            frost_yaml.push_str(&custom_punct_yaml_block);
            frost_yaml.push_str(stats_filter_block);
            frost_yaml.push_str(&custom_lua_yaml_block);
            frost_yaml.push_str(&shi_emoji_schema_block);

            // 白霜拼音 Octagram 上下文语言模型补丁
            let frost_grammar_block = format_grammar_block(
                config.rime_ice_toggles.enable_grammar,
                &config.rime_ice_toggles.grammar_model,
                config.rime_ice_toggles.grammar_collocation_max_length,
                config.rime_ice_toggles.grammar_collocation_min_length,
                false,
            );
            frost_yaml.push_str(&frost_grammar_block);

            let _ = validate_yaml(&frost_yaml, &format!("{}.custom.yaml", frost_id));
            let _ = fs::write(u_path.join(format!("{}.custom.yaml", frost_id)), &frost_yaml);
        }
    }

    // C. 薄荷拼音 (rime_mint 及变体)
    for mint_id in &["rime_mint", "rime_mint_simp", "rime_mint_flypy", "rime_mint_mspy", "mint_pinyin", "mint_pinyin_simp"] {
        let mint_schema = u_path.join(format!("{}.schema.yaml", mint_id));
        if mint_schema.exists() || config.schemas.iter().any(|s| s.enabled && s.id == *mint_id) {
            let mut mint_yaml = String::new();
            mint_yaml.push_str("# WeaselTune 生成的薄荷拼音专属定制补丁\n");
            mint_yaml.push_str("patch:\n");
            mint_yaml.push_str(&format!("  \"menu/page_size\": {}\n", config.style.page_size));

            let mut resets = std::collections::BTreeMap::new();
            if let Some(i) = resolve_switch_index_for_schema(user_dir, mint_id, "transcription") {
                resets.insert(i, if config.rime_ice_toggles.traditionalization { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, mint_id, "emoji_suggestion") {
                resets.insert(i, if config.rime_ice_toggles.emoji { 1 } else { 0 });
            }
            let mint_tone_on = config.rime_ice_toggles.spelling_hints || config.rime_ice_toggles.tone_display;
            if let Some(i) = resolve_switch_index_for_schema(user_dir, mint_id, "tone_display") {
                resets.insert(i, if mint_tone_on { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, mint_id, "full_shape") {
                resets.insert(i, if config.rime_ice_toggles.full_shape { 1 } else { 0 });
            }
            if let Some(i) = resolve_switch_index_for_schema(user_dir, mint_id, "ascii_punct") {
                resets.insert(i, if config.rime_ice_toggles.ascii_punct { 1 } else { 0 });
            }
            append_switch_resets(&mut mint_yaml, &resets);

            append_sorting_and_pin_patch(&mut mint_yaml, &config.rime_ice_toggles, false, false);
            if mint_tone_on {
                mint_yaml.push_str("  \"translator/spelling_hints\": 8\n");
                mint_yaml.push_str("  \"translator/always_show_comments\": true\n");
                mint_yaml.push_str("  \"translator/keep_comments\": true\n");
            } else {
                mint_yaml.push_str("  \"translator/spelling_hints\": 0\n");
                mint_yaml.push_str("  \"translator/always_show_comments\": false\n");
                mint_yaml.push_str("  \"translator/keep_comments\": false\n");
            }

            // 挂载用户自定义短语 (custom_phrase.txt)，使薄荷拼音原生支持自定义短语置顶
            mint_yaml.push_str("\n  # 挂载用户自定义短语 (custom_phrase.txt)\n");
            mint_yaml.push_str("  \"engine/translators/@before 0\": table_translator@custom_phrase\n");
            mint_yaml.push_str("  custom_phrase:\n");
            mint_yaml.push_str("    dictionary: \"\"\n");
            mint_yaml.push_str("    user_dict: custom_phrase\n");
            mint_yaml.push_str("    db_class: tabledb\n");
            mint_yaml.push_str("    enable_completion: false\n");
            mint_yaml.push_str("    enable_sentence: false\n");
            mint_yaml.push_str("    initial_quality: 99\n");

            mint_yaml.push_str(&fuzzy_yaml_block);
            mint_yaml.push_str(&build_effective_page_keys_yaml(user_dir, mint_id, &config.key_bindings.page_up_down_keys));
            mint_yaml.push_str(&custom_punct_yaml_block);
            mint_yaml.push_str(stats_filter_block);
            mint_yaml.push_str(&custom_lua_yaml_block_mint);
            mint_yaml.push_str(&shi_emoji_schema_block);

            let mint_grammar_block = format_grammar_block(
                config.rime_ice_toggles.enable_grammar,
                &config.rime_ice_toggles.grammar_model,
                config.rime_ice_toggles.grammar_collocation_max_length,
                config.rime_ice_toggles.grammar_collocation_min_length,
                false,
            );
            mint_yaml.push_str(&mint_grammar_block);

            let _ = validate_yaml(&mint_yaml, &format!("{}.custom.yaml", mint_id));
            let _ = fs::write(u_path.join(format!("{}.custom.yaml", mint_id)), &mint_yaml);
        }
    }

    // D. 万象拼音 (wanxiang 及变体)：仅在对应 .schema.yaml 存在或已启用时生成补丁，避免旧残留 .custom.yaml 被反复重写
    let wx_ids = ["wanxiang", "wanxiang_pinyin", "wanxiang_t9", "wanxiang_t9i", "wanxiang_lite", "wanxiang_pro", "wanxiang_pure"];
    let any_wx_present = wx_ids.iter().any(|wx_id| {
        u_path.join(format!("{}.schema.yaml", wx_id)).exists()
            || config.schemas.iter().any(|s| s.enabled && s.id == *wx_id)
    });

    // 检测到万象方案时，自动将 custom_phrase.txt 同步为万象所需的 custom_phrase.dict.yaml
    if any_wx_present {
        let _ = crate::phrases::sync_custom_phrase_dict_for_wanxiang(user_dir);
    }

    // 若存在万象方案且勾选了独立外挂词库，自动将无调词库转换为带调格式并扁平存放于根目录 wx_pack_<stem>.dict.yaml
    let wx_mounted_custom_dicts: Vec<&CustomDictItem> = config.custom_dicts.iter().filter(|d| d.enabled).collect();
    let mut wanxiang_pack_names: Vec<String> = Vec::new();
    if any_wx_present && !wx_mounted_custom_dicts.is_empty() {
        let tone_index = WanxiangToneIndex::load_from_user_dir(user_dir);
        for cd in &wx_mounted_custom_dicts {
            if cd.file_name == "custom_phrase.dict.yaml" {
                continue;
            }
            let src_path = {
                let p = PathBuf::from(&cd.full_path);
                if p.exists() {
                    p
                } else {
                    let p1 = u_path.join("custom_dicts").join(&cd.file_name);
                    if p1.exists() { p1 } else { u_path.join(&cd.file_name) }
                }
            };
            if !src_path.exists() {
                continue;
            }
            let stem = cd.file_name.trim_end_matches(".dict.yaml");
            let pack_name = format!("wx_pack_{}", stem);
            let dest_path = u_path.join(format!("{}.dict.yaml", pack_name));
            if let Some(ref idx) = tone_index {
                if convert_dict_for_wanxiang(&src_path, &dest_path, &pack_name, idx).is_ok() {
                    wanxiang_pack_names.push(pack_name);
                } else {
                    wanxiang_pack_names.push(cd.name.clone());
                }
            } else {
                wanxiang_pack_names.push(cd.name.clone());
            }
        }
    }

    for wx_id in &wx_ids {
        let wx_schema = u_path.join(format!("{}.schema.yaml", wx_id));
        if wx_schema.exists() || config.schemas.iter().any(|s| s.enabled && s.id == *wx_id) {
            // 保留原万象 .custom.yaml 中的 speller/algebra（含 wanxiang_algebra:/... 规则）；
            // 若原 .custom.yaml 缺失该规则，则自动从本机 <wx_id>.schema.yaml 补种，
            // 确保万象内置的 /zrm、/flypy、/mspy、/pinyin、/jjf、/zjf 等即时切换指令始终可用
            let existing_wx_custom = u_path.join(format!("{}.custom.yaml", wx_id));
            let mut preserved_wx_algebra: Vec<String> = Vec::new();
            let extract_wx_algebra_from_node = |node: &serde_yaml::Value, out: &mut Vec<String>| {
                let seq_opt = node.as_sequence().or_else(|| {
                    node.as_mapping()
                        .and_then(|m| m.get(&serde_yaml::Value::String("__patch".to_string())))
                        .and_then(|v| v.as_sequence())
                });
                let Some(seq) = seq_opt else {
                    return;
                };
                let has_wx_ref = seq.iter().any(|item| {
                    item.as_str()
                        .map(|s| s.contains("wanxiang_algebra:/"))
                        .unwrap_or(false)
                });
                if has_wx_ref {
                    for item in seq {
                        if let Some(s) = item.as_str() {
                            if s.contains("wanxiang_algebra:/") && !out.contains(&s.to_string()) {
                                out.push(s.to_string());
                            }
                        }
                    }
                }
            };
            if existing_wx_custom.exists() {
                if let Ok(raw) = fs::read_to_string(&existing_wx_custom) {
                    if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&raw) {
                        if let Some(patch_map) = val.get("patch").and_then(|p| p.as_mapping()) {
                            for key in &["speller/algebra", "speller/algebra/__patch", "speller/algebra/+"] {
                                if let Some(node) = patch_map.get(&serde_yaml::Value::String((*key).to_string())) {
                                    extract_wx_algebra_from_node(node, &mut preserved_wx_algebra);
                                }
                            }
                        }
                    }
                }
            }
            if preserved_wx_algebra.is_empty() && wx_schema.exists() {
                if let Ok(raw) = fs::read_to_string(&wx_schema) {
                    if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&raw) {
                        if let Some(node) = val.get("speller").and_then(|sp| sp.get("algebra")) {
                            extract_wx_algebra_from_node(node, &mut preserved_wx_algebra);
                        }
                    }
                }
            }

            let mut wx_yaml = String::new();
            wx_yaml.push_str("# RimeTune 生成的万象拼音专属定制补丁\n");
            wx_yaml.push_str("patch:\n");
            wx_yaml.push_str(&format!("  \"menu/page_size\": {}\n", config.style.page_size));

            let mut resets = std::collections::BTreeMap::new();
            // 万象繁简为开关组：s2s=0 (简体), s2t=1 (繁体)
            let s2t_num = if config.rime_ice_toggles.traditionalization { 1 } else { 0 };
            if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "s2t") {
                resets.insert(idx, s2t_num);
            }

            if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "super_tips") {
                resets.insert(idx, if config.rime_ice_toggles.super_tips { 1 } else { 0 });
            }
            if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "abbrev") {
                resets.insert(idx, if config.rime_ice_toggles.abbrev { 1 } else { 0 });
            }
            if !config.rime_ice_toggles.user_predict_mode.is_empty() {
                if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "user_predict_off") {
                    let v = match config.rime_ice_toggles.user_predict_mode.as_str() {
                        "off" => Some(0),
                        "reorder" => Some(1),
                        "post" => Some(2),
                        _ => None,
                    };
                    if let Some(r) = v {
                        resets.insert(idx, r);
                    }
                }
            }

            // 万象拼音中 tone_hint 作用于中文候选、english_chinese 作用于英文候选，二者互不冲突，可同时开启
            if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "chinese_english") {
                resets.insert(idx, if config.rime_ice_toggles.chinese_english { 1 } else { 0 });
            }
            if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "emoji") {
                resets.insert(idx, if config.rime_ice_toggles.emoji { 1 } else { 0 });
            }
            if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "full_shape") {
                resets.insert(idx, if config.rime_ice_toggles.full_shape { 1 } else { 0 });
            }
            if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "ascii_punct") {
                resets.insert(idx, if config.rime_ice_toggles.ascii_punct { 1 } else { 0 });
            }
            // 声调选项组: reset 1 为 tone_display (有声调), reset 2 为 full_pinyin (无声调)
            if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "tone_display") {
                resets.insert(idx, if config.rime_ice_toggles.tone_display { 1 } else { 2 });
            }
            // 注音选项组: reset 1 为 tone_hint (有声调注释), reset 0 为 comment_off (注释关)
            if let Some(idx) = resolve_switch_index_for_schema(user_dir, wx_id, "tone_hint") {
                resets.insert(idx, if config.rime_ice_toggles.spelling_hints { 1 } else { 0 });
            }
            append_switch_resets(&mut wx_yaml, &resets);

            append_sorting_and_pin_patch(&mut wx_yaml, &config.rime_ice_toggles, false, false);
            // 万象拼音强制依赖 translator/spelling_hints=30 与 always_show_comments=true 供 super_comment_preedit.lua / super_replacer 接管注释；
            // 是否显示拼音注释仅通过开关组 comment_off(0) / tone_hint(1) 控制，绝不可将 spelling_hints 设为 0 或 always_show_comments 设为 false！
            wx_yaml.push_str("  \"translator/spelling_hints\": 30\n");
            wx_yaml.push_str("  \"translator/always_show_comments\": true\n");

            let wx_is_non_full_pinyin = !preserved_wx_algebra.is_empty()
                && !preserved_wx_algebra.iter().any(|s| s.contains("全拼"));
            if !preserved_wx_algebra.is_empty() {
                wx_yaml.push_str("\n  # 保留万象方案布局与辅助码规则（支持 /zrm、/flypy、/mspy、/pinyin、/jjf、/zjf 等指令切换）\n");
                wx_yaml.push_str("  speller/algebra:\n");
                wx_yaml.push_str("    __patch:\n");
                for line in &preserved_wx_algebra {
                    wx_yaml.push_str(&format!("      - {}\n", line));
                }
            }
            if !wx_is_non_full_pinyin {
                wx_yaml.push_str(&fuzzy_yaml_block);
            }
            wx_yaml.push_str(&build_effective_page_keys_yaml_with_extras(
                user_dir,
                wx_id,
                &config.key_bindings.page_up_down_keys,
                &[
                    ("always", "Control+e", "chinese_english"),
                    ("always", "Control+Shift+E", "chinese_english"),
                ],
            ));
            wx_yaml.push_str(&custom_punct_yaml_block);
            wx_yaml.push_str(stats_filter_block);
            append_wanxiang_engine_toggles_yaml(&mut wx_yaml, &config.rime_ice_toggles);
            wx_yaml.push_str(&custom_lua_yaml_block);
            wx_yaml.push_str(&shi_emoji_schema_block);

            // 万象拼音外挂自定义词库挂载 (translator/packs，已自动转换为带声调格式)
            if !wanxiang_pack_names.is_empty() {
                wx_yaml.push_str("\n  # 万象拼音外挂自定义词库 (已自动转换为带声调格式)\n");
                wx_yaml.push_str("  \"translator/packs\":\n");
                for pack in &wanxiang_pack_names {
                    wx_yaml.push_str(&format!("    - {}\n", pack));
                }
            } else {
                wx_yaml.push_str("\n  # 无启用的外挂自定义词库\n");
                wx_yaml.push_str("  \"translator/packs\": []\n");
            }

            // 万象拼音 Octagram 语言模型补丁
            let wx_grammar_block = format_grammar_block(
                config.rime_ice_toggles.enable_grammar,
                &config.rime_ice_toggles.grammar_model,
                config.rime_ice_toggles.grammar_collocation_max_length,
                config.rime_ice_toggles.grammar_collocation_min_length,
                true,
            );
            wx_yaml.push_str(&wx_grammar_block);

            let _ = validate_yaml(&wx_yaml, &format!("{}.custom.yaml", wx_id));
            let _ = fs::write(u_path.join(format!("{}.custom.yaml", wx_id)), &wx_yaml);
        }
    }

    // E. 用户启用的其他第三方常规方案 (通用开关与按键绑定)
    let handled_ids = [
        "rime_ice",
        "double_pinyin", "double_pinyin_mspy", "double_pinyin_flypy",
        "double_pinyin_sogou", "double_pinyin_abc", "double_pinyin_ziguang", "double_pinyin_jiajia",
        "rime_frost", "frost_pinyin", "frost",
        "rime_frost_double_pinyin", "rime_frost_double_pinyin_flypy",
        "rime_frost_double_pinyin_mspy", "rime_frost_double_pinyin_sogou",
        "rime_frost_double_pinyin_ziguang", "rime_frost_double_pinyin_abc",
        "rime_frost_moqi_single_xh", "rime_frost_t9", "rime_frost_wubi86",
        "rime_mint", "rime_mint_simp", "rime_mint_flypy", "rime_mint_mspy", "mint_pinyin", "mint_pinyin_simp",
        "wanxiang", "wanxiang_pinyin", "wanxiang_t9", "wanxiang_t9i", "wanxiang_lite", "wanxiang_pro", "wanxiang_pure",
    ];
    for s in &config.schemas {
        if s.enabled && !handled_ids.contains(&s.id.as_str()) && !s.id.starts_with("wanxiang") && !is_ice_family(&s.id) {
            let mut other_yaml = String::new();
            other_yaml.push_str(&format!("# RimeTune 生成的方案定制补丁: {}\n", s.name));
            other_yaml.push_str("patch:\n");
            other_yaml.push_str(&format!("  \"menu/page_size\": {}\n", config.style.page_size));
            append_sorting_and_pin_patch(&mut other_yaml, &config.rime_ice_toggles, false, false);
            other_yaml.push_str(&format!(
                "  \"translator/spelling_hints\": {}\n",
                if config.rime_ice_toggles.spelling_hints { 8 } else { 0 }
            ));

            let mut resets = std::collections::BTreeMap::new();
            if let Some(detail) = resolve_switch_detail_for_schema(user_dir, &s.id, "traditionalization") {
                let val = if detail.is_simplification_reversed {
                    if config.rime_ice_toggles.traditionalization { 0 } else { 1 }
                } else {
                    if config.rime_ice_toggles.traditionalization { 1 } else { 0 }
                };
                resets.insert(detail.index, val);
            }
            if let Some(detail) = resolve_switch_detail_for_schema(user_dir, &s.id, "full_shape") {
                resets.insert(detail.index, if config.rime_ice_toggles.full_shape { 1 } else { 0 });
            }
            if let Some(detail) = resolve_switch_detail_for_schema(user_dir, &s.id, "ascii_punct") {
                resets.insert(detail.index, if config.rime_ice_toggles.ascii_punct { 1 } else { 0 });
            }
            if let Some(detail) = resolve_switch_detail_for_schema(user_dir, &s.id, "emoji") {
                resets.insert(detail.index, if config.rime_ice_toggles.emoji { 1 } else { 0 });
            }
            if let Some(detail) = resolve_switch_detail_for_schema(user_dir, &s.id, "search_single_char") {
                resets.insert(detail.index, if config.rime_ice_toggles.search_single_char { 1 } else { 0 });
            }
            if let Some(detail) = resolve_switch_detail_for_schema(user_dir, &s.id, "dict_comment") {
                let dc_val = if config.rime_ice_toggles.spelling_hints { 0 } else if config.rime_ice_toggles.dict_comment_chinese_to_english || config.rime_ice_toggles.dict_comment_english_to_chinese { 1 } else { 0 };
                resets.insert(detail.index, dc_val);
            }
            append_switch_resets(&mut other_yaml, &resets);

            if !config.rime_ice_toggles.enable_radical_pinyin {
                other_yaml.push_str("  \"recognizer/patterns/radical_lookup\": \"\"\n");
            }

            other_yaml.push_str(&fuzzy_yaml_block);
            other_yaml.push_str(&build_effective_page_keys_yaml(user_dir, &s.id, &config.key_bindings.page_up_down_keys));
            other_yaml.push_str(&custom_punct_yaml_block);
            other_yaml.push_str(stats_filter_block);
            other_yaml.push_str(&custom_lua_yaml_block);
            other_yaml.push_str(&shi_emoji_schema_block);

            let _ = validate_yaml(&other_yaml, &format!("{}.custom.yaml", s.id));
            let _ = fs::write(u_path.join(format!("{}.custom.yaml", s.id)), &other_yaml);
        }
    }

    // 维护英文大小写派生规则补丁 (melt_eng.custom.yaml)
    let melt_schema = u_path.join("melt_eng.schema.yaml");
    let melt_custom = u_path.join("melt_eng.custom.yaml");
    let has_melt = melt_schema.exists() || melt_custom.exists() || is_ice_active || config.schemas.iter().any(|s| s.id == "melt_eng");
    if has_melt {
        let derive_rule = if config.rime_ice_toggles.melt_eng_all_case {
            "derive/^.+$/\\L$0/"
        } else {
            "derive/^.{4,}$/\\L$0/"
        };
        let mut patch_map = serde_yaml::Mapping::new();
        if melt_custom.exists() {
            if let Ok(c) = fs::read_to_string(&melt_custom) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&c) {
                    if let Some(p) = val.get("patch").and_then(|p| p.as_mapping()) {
                        patch_map = p.clone();
                    }
                }
            }
        }
        let algebra_list = vec![
            serde_yaml::Value::String("erase/^xx$/".to_string()),
            serde_yaml::Value::String(derive_rule.to_string()),
        ];
        patch_map.insert(
            serde_yaml::Value::String("speller/algebra".to_string()),
            serde_yaml::Value::Sequence(algebra_list),
        );
        let mut root_map = serde_yaml::Mapping::new();
        root_map.insert(
            serde_yaml::Value::String("patch".to_string()),
            serde_yaml::Value::Mapping(patch_map),
        );
        let header = format!(
            "# WeaselTune 生成的英文大小写派生规则定制补丁 (melt_eng)\n# 英语派生规则: {}\n",
            if config.rime_ice_toggles.melt_eng_all_case {
                "开启任意长度英文大小写不敏感匹配 (支持 2-3 字母缩写如 apk -> APK, mac -> Mac)"
            } else {
                "四个字母以上派生全小写 (雾凇新版规范，避免简拼重码)"
            }
        );
        if let Ok(yaml_body) = serde_yaml::to_string(&serde_yaml::Value::Mapping(root_map)) {
            let _ = fs::write(&melt_custom, format!("{}{}", header, yaml_body));
        }
    }

    Ok(())
}
