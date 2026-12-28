# 📦 RimeTune 版本更新日志 (Changelog)

本文档记录 **RimeTune（中州韵输入法配置中心）** 各版本的完整更新内容、问题修复与新特性说明。

---

## v0.4.5

### ✨ 新特性（同步 WeaselTune v0.4.0–v0.4.1 + PR #12）
* **新增 7 项万象底层输入特性开关**（仅作用于 `wanxiang*.custom.yaml`，默认全部跟随万象原生行为）：
  - 中文拼音字母补全联想（`translator/enable_completion`）；
  - 英文 / 混输前缀联想（`wanxiang_english/enable_completion` + `wanxiang_mixedcode/enable_completion`）；
  - 中英混输自动加空格（`wanxiang_english/english_spacing`：智能默认 / 关闭 / 前加 / 后加）；
  - 斜杠 `/` 符号表与特殊指令开关；
  - `Ctrl + 1~0` 局部上屏开关（避免与浏览器/IDE 切标签快捷键冲突）；
  - 无感自动造词开关（`translator/core_word_length` + `add_user_dict/enable_auto_phrase`）；
  - 网址 / 邮箱直通识别开关（`recognizer/patterns/url & email`）。

### 🛠️ 问题修复与体验优化
* **完善无 `*.custom.yaml` 时的基础方案开关默认状态读取**：`get_schema_toggles_and_fuzzy` 与 `load_unified_config` 同步读取基础 `*.schema.yaml` 中的 `dict_comment_filter`、`dict_lang`（修复雾凇修改版重装后中译英/中译日误显）、`tone_hint`、`user_predict_mode` 与 `grammar.language`；
* **保留 `custom_phrase.dict.yaml` 标准头部**：`save_custom_phrases` 写入 `.dict.yaml` 文件时自动保留 `--- / name / version / sort / use_preset_vocabulary / ...` 头部；
* **优化自定义短语页面状态显示**：修复 `PhrasesView` 在异步加载完成前或仅存在 `custom_phrase.dict.yaml` 时误显示 `(未创建)` 的问题，监听短语数量实时刷新，并补充万象专属提示。

---

## v0.4.4

### ✨ 新特性与跨平台适配（同步 WeaselTune v0.3.9 + PR #11）
* **小狼毫 `0.18+` 高级渲染字段、模拟器联动与字体检测**：
  - `WeaselStyleConfig` 补全 `antialias_mode`、`hover_type`、`label_format`、`mark_text`、`paging_on_scroll`、`ascii_tip_follow_cursor`、`shadow_offset_x/y`、`hilite_padding_x/y` 读写支持（**仅 Windows 写入与展示「高级渲染与交互（小狼毫 0.18+）」卡片**，macOS / Linux 自动隐藏并忽略）；
  - 实时候选框模拟器联动支持 `label_format`、`mark_text`、`shadow_offset_x/y` + `shadow_color` 与 `hilite_padding_x/y`，保留 macOS 专属 `px` 字号单位、默认 `%s.` 序号格式与紧凑行距；
  - 快捷字体按钮对照 `systemFonts` 检测，本机未安装的字体自动置灰并标注 **`(未安装)`**。
* **万象专属增强**：
  - 新增万象 **`user_predict`（上下文学习与预测）** 四档切换（方案默认 / 关闭预测 / 上下文调频 / 弹出预测）；
  - 未显式覆盖 `grammar/language` 时自动回退探测基础 `*.schema.yaml` 内置的 `grammar.language` 与搭配长度参数；
  - 新增 `.dict.yaml` YAML 头部跳过解析，万象方案无 `custom_phrase.txt` 时自动回退读取与统计 `custom_phrase.dict.yaml`。

### 🐛 问题修复
* **修复外观页修改 `page_size` 不生效**：`save_weasel_config()` 在全平台无损同步更新 `default.custom.yaml` 的 `"menu/page_size"`（及已启用方案中已显式覆写的 `"menu/page_size"`），`load_unified_config()` 同步从 `default.custom.yaml` 读取以保持一致；
* **Windows `WeaselServer.exe /q` 2 秒超时保护**（PR #11）：在 `stop_weasel_server()` 中增加 2 秒超时等待与强制结束兜底，避免部署重启卡死。

---

## v0.4.3

### 🇯🇵 新特性（同步 WeaselTune v0.3.8）
* **接入雾凇拼音「中文 → 日文释义」开关（与中译英互斥）**：
  - 对齐 `harry10086/rime-ice` 青简日语释义表功能，后端 `RimeIceToggles` 新增 `dict_comment_chinese_to_japanese`（兼容旧配置默认 `false`）；
  - 保存补丁同步写入 `enable_chinese_to_japanese` 与 `dict_lang` 开关默认值（**中译日为 `1`、中译英为 `0`**），读取时依据 `dict_lang` 自动消歧，并与「候选词旁显示拼音」保持互斥；
  - 将「中英日词典释义滤镜（Lua 增强）」重排为工整 **`2×2` 网格**：左上采用 **「关闭 / 中→英 / 中→日」** 三选一分段开关直观体现互斥关系，右上为独立的「英文 → 中文释义」开关，下方对齐「最大释义项数」与「最大字符上限」两个滑块；
  - 实时候选框模拟器联动支持中译日示例（如 `n. 霧氷|むひょう`），保留 macOS `px` 与 Windows `pt` 字号单位差异；
  - 「方案下载与更新」中「雾凇拼音 · Harry 修改版」的简介与标签同步补充中译日说明（`中英日互译`）。

### 🎨 界面排版完善
* **补齐外观与皮肤页面对称两列排版**：
  - 将「皮肤预设与实时调色盘」改为全宽置顶并采用自适应多列色块网格（`repeat(auto-fit, minmax(260px, 1fr))`）；
  - 下方卡片重构为固定对称两列等高网格（第一行：字体与字号 ｜ 圆角、边框与行内预编辑；第二行：排列布局与候选词个数 ｜ 窗口内边距与间距排版；底部全宽：系统与交互集成），完整保留 Windows / macOS / Linux 平台差异提示。

---

## v0.4.2

### 🐛 问题修复
* **修复 Issue #7（macOS 等平台修改「输入特性与反查扩展」后无法保存生效）**：
  - 根因：`v0.4.0` 引入 `build_effective_page_keys_yaml` 后，与旧的 `build_schema_bindings_block` 同时输出了重复的 `"key_binder/bindings"` 键，导致包含 `build/<schema_id>.schema.yaml` 时生成的 `*.custom.yaml` 出现 YAML 重复键；
  - 新增 `build_effective_page_keys_yaml_with_extras`，统一合并并去重 `select_first_character` / `select_last_character`、方案专属快捷绑定（`Control+e` / `Control+Shift+E`）、原有非翻页绑定与勾选的翻页键，彻底杜绝重复键；
  - 新增回归测试 `test_no_duplicate_key_binder_bindings_with_build_schema`。

### 🎨 界面优化（同步 WeaselTune v0.3.7）
* **实时候选框模拟器全面升级**：
  - 支持 **置顶预览（吸顶固定，可开关）**，滚动调整配色、字体或间距时始终实时可见；
  - 新增 **「模拟暗色主题」** 预览按钮，一键切换亮/暗环境并同步加载 `color_scheme_dark` 暗色皮肤；
  - 横排候选词溢出时支持居中安全横向滚动（`safe center`），不再裁切首尾候选词；
  - 对齐关闭行内预编辑时的渲染效果（`wu song` 高亮块 + `^` 指示符，共用 `hilited_corner_radius`），同时保留 macOS `px` 与 Windows `pt` 字号单位差异。
* **多页面排版优化**：
  - 修复 `AppearanceView` 中 `margin_x` / `margin_y` / `candidate_spacing` / `spacing` 滑块数值单位换行问题；
  - 优化「中英双向词典释义滤镜」为扁平自适应等高网格；
  - 修复「输入特性与反查扩展」中「候选词旁显示拼音 (注音提示)」开关在小屏/高 DPI 下溢出卡片边框的问题；
  - 「方案下载与更新」各分区卡片（方案、语法模型、可选 Lua 插件）统一改为单列（一行一张）。

---

## v0.4.1

### 🧭 导航结构重构
* **拆分「方案与词库」/「方案特性开关」并内嵌「打字统计」**：
  - 原「拼音方案与词库」拆分为 **「方案与词库」**（方案特色介绍、方案选择与词库管理）和 **「方案特性开关」**（模糊音、中英释义、方案开关、Octagram 语言模型、候选排序、自定义 Lua 与诗Emoji），按页面模式按需拉取数据；
  - 将 **「打字统计」** 嵌入 **「仪表盘」** 下方展示，移除独立侧边栏入口，侧边栏精简重排为 9 项。

### 🐛 问题修复与跨平台适配（同步 WeaselTune v0.3.6）
* **外观与应用规则保存与方案补丁解耦 (`save_weasel_config`)**：
  - 在「外观与皮肤」与「应用专属规则」页面保存时，仅写入当前平台的前端配置文件，不再触碰 `user.yaml`、`default.custom.yaml` 或任何方案 `*.custom.yaml`（避免覆盖用户在 `Ctrl+~` 中切换的注释/方案开关）：
    - **Windows**：`weasel.custom.yaml`
    - **macOS**：`squirrel.custom.yaml`（完整保留 `ABGR`、`srgb`、`border_color = back_color` 等鼠须管修复）
    - **Linux**：清理残留 `weasel.custom.yaml`，写入 `fcitx5.custom.yaml`、`fcitx5.yaml` 及 `build/fcitx5.yaml`
* **万象拼音与预览修复**：
  - 修正万象方案因 `translator/spelling_hints: 30` 误判注音开关开启的问题；
  - 保存万象补丁时保留并以官方 `speller/algebra.__patch` 格式补种 `wanxiang_algebra:/...` 规则，修复 `/zrm`、`/flypy`、`/mspy`、`/pinyin` 等斜杠切换双拼/全拼指令失效问题；双拼布局下自动跳过全拼模糊音代数规则，并修正 `/wx` 指令说明；
  - `CandidatePreview` 按方案家族准确控制英文释义预览（保留 macOS `px` 与 Windows `pt` 字号单位差异）；
  - 修复方案特色卡片中过长触发指令标题不换行溢出问题，并在「自定义标点映射」说明中补充标注「仅在中文输入 + 中文标点模式下生效」。

---

## v0.4.0

### ✨ 新特性
* **完整同步 WeaselTune v0.3.2–v0.3.5 核心功能（全平台适配）**：
  - **自定义标点映射面板 (`CustomPunctCard`)**：支持可视化增删改查 `punctuator/half_shape/+` 与 `punctuator/full_shape/+` 自定义标点规则，自动无损写入方案补丁；
  - **自定义 Lua 插件脚本管理 (`CustomLuaCard`)**：支持在 `lua/custom/` 目录下新增、编辑、语法校验与删除自定义 Lua 脚本，并对 macOS WKWebView 将删除确认改为内联二次点击确认；
  - **师 Emoji（`shi_emoji`）扩展插件支持**：方案商店新增「插件」分区，支持一键下载安装/卸载 `shi_emoji` 并提供专属开关配置卡片 (`ShiEmojiCard`)；
  - **跨平台 `.zip` 配置迁移包导入/导出**：备份与恢复中心新增一键打包导出/导入完整配置迁移包（含 `rimetune_custom_patches.json` 与 `lua/custom/*.lua`，兼容读取 `weaseltune_custom_patches.json`），原生文件对话框分别适配 Windows (PowerShell)、macOS (`osascript`) 与 Linux (`zenity`)；
  - **外观设置新增深色模式配色选择器 (`color_scheme_dark`)**：支持为深色模式独立指定备用配色方案；
  - **更新检查与下载增强**：为 `reqwest` 启用 `system-proxy`（保留 Linux `rustls-tls` 兼容性），细化 GitHub API `403`/`429` 限流错误提示并为部分资源下载增加重定向回退；Windows 便携版自更新脚本升级为纯 ASCII PowerShell（UTF-8 BOM、`Wait-Process`、失败自动回滚与日志记录），启动时自动清理残留 `.old` 文件。

### 🎨 界面布局与交互优化
* **紧凑型方案特色卡片与悬停详情气泡**：将「拼音方案与词库」中的方案特色介绍重构为紧凑网格卡片（单行截断描述），鼠标悬停弹出详情气泡提示（支持边界自动翻转防溢出）；
* **统一输入方案选单位置**：将独立组件 `<SchemaListCard />` 移至「方案特色介绍」正下方，并移除「输入行为与按键」页面中重复的方案选单区块。

### 🐛 问题修复与稳定性增强
* **无损合并与跨平台安全护栏**：`weasel.custom.yaml` / `squirrel.custom.yaml` 写入时无损保留未知 `patch:` 键与扩展配色项，同时完整保留 macOS 鼠须管既有修复（`ABGR` / `srgb`、`border_color` 对齐背景色、`candidate_list_layout`、字体规范化与内边距/行距映射）；
* **方案安装/卸载与备份恢复加固**：安装或卸载方案后自动修复 `default.custom.yaml` 方案列表 (`repair_default_schema_list`)，卸载时同步清理 `build/` 与 `wx_pack_*` 缓存；快照恢复增加 YAML 校验与重复键清理，并默认自动重新部署；
* **翻页键与方案细节修复**：新增 `build_effective_page_keys_yaml`（写入 `key_binder/import_preset: ~`）、薄荷拼音 `@before 1` 偏移、万象死 `.custom.yaml` 防护与 `custom_phrase.dict.yaml` 同步，以及 `weasel-0.18.0` / `weasel-0.17.4` 安装路径回退探测。

---

## v0.3.10

### ✨ 新特性
* **万象拼音外挂词库自动转带声调与原生 `translator/packs` 挂载**：
  - 自动读取本地万象单字声调表 `dicts/zi.dict.yaml`（兼容 Pro 版 `;辅助码`），将勾选的无声调扩展词库流式转换为万象带声调格式并扁平输出至 `wx_pack_<词库名>.dict.yaml`，通过原生 `translator/packs` 无损挂载；
  - 支持多音字按读音精准消歧、`ü`/`v`/`lue`/`nue` 兼容、无拼音列自动补全与基于 `mtime` 的增量缓存，同时自动过滤万象中文主词典不支持的非拼音英文词条，原 `custom_dicts/` 无调词库保持原样不变；
  - 排除万象系统内置模板词典 `custom_phrase.dict.yaml` 被误扫为外挂词库，删除词库时同步清理对应 `wx_pack_*.dict.yaml` 缓存，并在「方案与特性」页面补充万象专属挂载说明。

### 🐛 问题修复与体验优化
* **全面修复万象拼音注释显示与整句准确率调优**：
  - 修复万象补丁误写 `translator/spelling_hints: 0` 与 `always_show_comments: false` 导致 `super_comment_preedit.lua` 与 `english_chinese` 英译中释义无法显示的问题；
  - 解除万象方案下 **「候选词注音 (`tone_hint`)」** 与 **「英译中释义 (`english_chinese`)」** 的互斥限制，支持同时开启（中文候选显示带调拼音、英文候选显示中文释义）；
  - 对齐万象官方 Octagram 语言模型最优参数（`collocation_min_length: 2`、`rear_penalty: -18`），恢复二字词上下文预测加权并同步更新前端推荐提示。

---

## v0.3.9

### ✨ 新特性
* **全平台应用内一键自动下载更新与重启安装**：
  - 点击「检查软件更新」或启动自动提醒弹窗发现新版本后，自动按当前操作系统与 CPU 架构精准匹配对应安装包（Windows `RimeTune.exe`、macOS `universal.dmg`、Linux `.AppImage` / `.deb` / `.rpm`）；
  - 新增 **「立即自动下载更新」** 按钮与实时流式下载进度条，内置 **GitHub 直连 → `ghfast.top` → `gh-proxy.com`** 自动镜像回退加速；
  - **平台原生自动替换重启**：Windows 便携版静默替换 `RimeTune.exe` 并自动重启；macOS（位于 `/Applications/RimeTune.app` 时）静默挂载 DMG、`ditto` 替换、清除隔离属性并自动重启；Linux AppImage 自动替换自身并重启（`.deb`/`.rpm` 自动下载至下载目录并打开）。

### 🐛 问题修复（macOS 鼠须管专项彻底修复）
* **彻底修复 macOS 鼠须管皮肤重载红蓝通道反转（如抹茶橄榄绿 `#4D7C0F` 变成翠蓝绿 `#0F7C4D`）**：
  - 修复 `load_unified_config` 在 `color_format` 缺省时误按 `rgba` 解析导致每次保存/重载翻转 R/B 通道的缺陷，现严格遵循 Rime 默认 `abgr` 标准，保存与重载双次往返 100% 零色差；
* **彻底修复 macOS 鼠须管内边距与竖排候选行距失效（高亮条紧贴窗口边缘）**：
  - macOS 下写入鼠须管原生布局键名：`style/border_width`（水平内边距 `margin_x`）、`style/border_height`（垂直内边距 `margin_y`）与 `style/line_spacing`（竖排候选行距），并将 `border_color` 与 `back_color` 保持一致以呈现纯净内边距留白，同时 macOS 候选框预览字号与行内间距 1:1 对齐真实渲染；
* **彻底修复 macOS 鼠须管字体扫描与字体库列表截断问题**：
  - macOS 下升级为调用原生 AppKit `NSFontManager.availableFontFamilies` 获取精确字体族名（完整涵盖系统内置中文字体 `Songti SC` / `Kaiti SC` / `Heiti SC` 与 `~/Library/Fonts` 用户字体），同时写入 `squirrel.custom.yaml` 时自动规范化「霞鹜文楷 / 思源黑体 / 苹方 / 华文楷体」等中文显示名；
  - 移除系统字体库前 80 条截断限制（解决列表只排到 `D` 且多为纯英文字体的问题），新增 **「中文字体 / 全部字体」** 切换标签并将中文字体置顶排序，避免选中纯英文字体导致汉字无变化。

---

## v0.3.8

### 🎨 外观预览与布局对齐
* **彻底对齐实时候选框模拟器与实际渲染效果**：
  - **修复 0 边框 / 0 圆角误渲染问题**：修正 `border_width` 与 `corner_radius` 为 `0` 时在预览中被错误回退为 `1px` 边框或 `8px` 圆角的逻辑，无边框皮肤预览现与实际效果完全一致；
  - **修复竖排高亮条宽度与贴边裁剪**：竖排候选列表改为全宽拉伸（`stretch`）并开启外框圆角裁剪（`overflow: hidden`），`margin_x / margin_y` 为 `0` 时高亮条准确贴边撑满；
  - **统一原生 `pt` 字号单位与常规字重**：预览中候选词、序号与注释字号由 `px` 统一改为原生 **`pt`**，取消高亮词强制加粗，并移除多余序号句点以对齐默认 `label_format: "%s"`；
  - **精准还原框内预编辑区配色**：关闭行内预编辑时，顶部拼音编码区真实应用皮肤的 `text_color`、`hilited_text_color` 与 `hilited_back_color`。

### 🔧 问题修复与交互优化
* **完善 Windows `weasel.custom.yaml` 布局键名兼容**：后端读写补齐小狼毫 `style/layout/round_corner`（高亮圆角）与 `style/layout/border`（边框宽度）别名同步，避免实际部署后继续继承 `weasel.yaml` 默认值；
* **皮肤调色盘新增「普通序号标签 (`label_color`)」**：支持实时调整非高亮候选项的 `1 2 3` 序号颜色，并补充边框颜色生效条件说明；
* **优化「编码与候选间距 (`spacing`)」交互提示**：开启行内预编辑时动态提示该间距仅在关闭行内预编辑（框内显示拼音）时生效。

---

## v0.3.7

### ✨ 新特性
* **新增「候选词排序与调频控制」管理面板（[方案与特性] 页面）**：
  - **动态自动调频 (`translator/enable_user_dict`)**：全方案通用，支持一键切换动态调频 / 固定词序；
  - **长词优先排位 (`long_word_filter`)**：雾凇全拼支持开关控制，雾凇双拼自动识别未挂载该滤镜并给出提示；
  - **降低英文候选排位 (`reduce_english_filter/mode`)**：支持 `智能降权 (custom)` / `全部降权 (all)` / `关闭降权 (none)` 三档切换；
  - **特定编码置顶 / 排序管理面板 (`pin_cand_filter`)**：支持新增、编辑、删除、规则上下移动、同编码内多候选词左右一键调序、`>` 分隔含空格词组以及一键恢复雾凇默认规则；显式清空时写入 `"pin_cand_filter": []` 防止回退继承默认置顶。

### 🐛 问题修复与体验优化
* **修复仪表盘「Octagram 语言模型」卡片误显示首个扫描模型的问题**：
  - 读取当前真实生效的 `enable_grammar` 与 `grammar_model`，顶部明确区分「已启用 · 共 N 个」与「未启用 · 本地 N 个」；
  - 完整列出本地识别到的所有 `.gram` 语言模型及文件体积，为当前正在使用的模型高亮标注绿色 **`使用中`** 徽章，其余本地模型标注 **`已就绪`**。
* **完善文档**：更新 `README.md` 开源许可证（GPL-3.0）说明。

---

## v0.3.6

### ✨ 新特性
* **全新「方案下载与更新」中心（开源拼音方案、语言模型与扩展词库一站式管理）**：
  - 侧边栏置于「仪表盘」正下方，内置 **5 大主流开源拼音方案**（雾凇 Harry 修改版、雾凇官方原版、万象 Base/Lite/Pure/Pro + 9 种 Pro 辅助码变体、薄荷拼音、白霜拼音），雾凇原版与 Harry 版基于内容指纹精准互斥识别；
  - **双语言模型按需选装**：集成 **万象 LTS (`wanxiang-lts-zh-hans.gram`)** 与 **Qwen3-14B 轻量语法模型 (`qwen14b-zh-hans.gram`, 自动 Gzip 解压)**，并在语言模型卡片中按所选模型自动适配推荐搭配长度（万象 `6 / 3`，Qwen 等轻量模型 `5 / 2`）；
  - **29 份按需选装扩展词库**：内置 Qwen3-14B 校准扩展词库（6 份）与白霜拼音分类细胞词库（23 份），下载至 `custom_dicts/` 后自动出现在「拼音方案与词库 &rarr; 自定义外挂词库」中自由勾选挂载；
  - **智能更新检测与限流保护**：独立追踪各变体版本（`variant_versions`），已安装项支持先「检查更新」再决定下载、单卡定向请求、5 分钟内存缓存及 `releases/latest` 403 限流兜底，内置直连与多 GitHub 镜像加速；
  - **精确文件追踪、一键卸载与「干净切换」**：安装/卸载前自动创建快照备份，采用 `rimetune_installed_schemas.json`（兼容读取旧 `weaseltune_installed_schemas.json`），严密保护全平台用户自定义文件（`*.custom.yaml`、`custom_phrase*.txt`、`fcitx5.yaml`、`installation.yaml`、`user.yaml`、`*.userdb/`、`sync/`、`rimetune_backups/`）。
* **补齐白霜拼音与万象拼音「中英互译模式 (`chinese_english`)」开关卡片**：在「拼音方案与词库」中提供可视化开关，并与「候选词旁显示拼音」自动互斥联动。
* **启动自动检查版本更新与新版本提醒**：
  - 应用启动后自动在后台静默检查 GitHub Releases 最新版本（离线或网络异常时不打扰），发现新版本时立即弹窗提示更新内容，并在左下角高亮显示 `发现新版本` 红点徽标，支持「暂不提醒此版本」；
  - 底层更新检测升级为纯 Rust `reqwest`（`rustls-tls`）并支持 GitHub API 403 限流时的 `releases/latest` 重定向兜底解析。

### 🐛 问题修复与跨平台优化
* **彻底修复 macOS 鼠须管（Squirrel 0.16 / 1.0+）候选词横排设置无效的问题**：
  - 新版鼠须管已废弃 `style/horizontal`，改用 `style/candidate_list_layout`（`linear` 横排 / `stacked` 竖排）；现已在写入 `squirrel.custom.yaml` 时同步输出 `style/candidate_list_layout`，读取时双向兼容。
* **方案选单快捷键（`switcher/hotkeys`）支持全部删除 / 不设置任何快捷键**：
  - 解除前后端在快捷键列表为空时强制回退默认快捷键的限制，新增「清空全部（不设置）」按钮，后端向 `default.custom.yaml` 规范写入 `"switcher/hotkeys": []` 并持久保留空列表状态。
* **全平台网络栈与文件覆盖安全加固**：
  - 网络客户端采用纯 Rust `rustls-tls` 替代 `native-tls`，消除 Linux `.AppImage` 跨发行版 OpenSSL ABI 依赖与 ARM64 交叉构建风险；
  - Windows 下覆盖/卸载前通过 `#[cfg(windows)]` 静默暂停 `WeaselServer.exe`（附带 RAII 恢复守卫），结合原子临时文件替换（`replace_file_safely`）彻底避免 `os error 1224` 内存映射占用报错，部署后自动拉起刷新会话；macOS / Linux 自动走原生部署重载流程。

---

## v0.3.5

### ✨ 新特性
* **新增「自定义皮肤手动删除」功能**：
  - 在「外观与皮肤」下拉列表中自动为自定义新建/导入的皮肤标注 `[自定义]` 徽标；
  - 选中自定义皮肤时右上角显示「删除此皮肤」按钮（带二次确认与默认皮肤自动回退），**原始自带皮肤受保护不可删除**。
* **新增「动态词频调整 (`translator/enable_user_dict`)」通用开关**：
  - 在「方案与特性 &rarr; 输入特性与反查扩展」中新增动态词频调整开关，支持一键切换 **动态调频（自动学习并置顶常用词、记忆自造词）** 与 **固定词频（锁定词库原始静态词序，适合固定候选位次盲打或搭配语言模型追求稳定排序）**；
  - 全量覆盖雾凇全拼/双拼、白霜拼音、薄荷输入法、万象拼音、朙月拼音及其他常规 Rime 方案，自动读取真实状态并持久化写入 `*.custom.yaml`。
* **macOS 鼠须管（Squirrel）应用自动探测与全量扫描**：
  - 通过 macOS 原生免权限弹窗的 `/usr/bin/lsappinfo list` 实时捕获当前运行中的所有前台应用及其准确 Bundle ID，并在应用规则顶部以绿色运行胶囊呈现，支持一键添加；
  - 自动扫描 `/Applications`、`~/Applications`、`/System/Applications` 与 `Utilities` 中的 `.app` 应用程序包，通过 `/usr/bin/plutil` 读取真实的 `CFBundleIdentifier` 提供输入框自动联想补全；
  - 在「应用专属规则」内置 macOS 终端一行命令查询 Bundle ID 指南（`osascript` / `mdls`）。

### 🐛 问题修复与体验优化
* **彻底修复 macOS 鼠须管皮肤色值红蓝反转（如“搜狗红”部署后变蓝）的问题**：
  - 鼠须管（Squirrel）原生严格按 `ABGR`（`0xBBGGRR`）解析十六进制色值，不支持小狼毫专属的 `color_format: argb / rgba`；
  - 在 macOS 写入 `squirrel.custom.yaml` 时强制将所有皮肤色值统一自动转换为标准 6 位 `ABGR` 输出，确保内置及导入皮肤部署后与预览器 100% 色彩一致。
* **彻底修复 macOS 鼠须管皮肤过一段时间变为黑白的问题**：
  - 修复默认将 `style/color_scheme_dark` 硬编码为鼠须管未内置的 `"nord"`，导致 macOS 系统在自动切换深色模式或刷新外观时回退为默认 `native` 黑白样式的缺陷；
  - 前端切换皮肤时同步更新 `color_scheme_dark`，后端保存 `squirrel.custom.yaml` 时自动对齐暗色皮肤并强制写入当前激活皮肤的完整 `preset_color_schemes` 定义，确保配置 100% 自包含。
* **彻底修复 macOS 字体选择栏文字全部重叠无法看清的问题**：
  - 修复 macOS WKWebView 中 CSS Grid 直接设置 `maxHeight` + `overflowY: auto` 导致隐式行高被压缩重叠的渲染 Bug，拆分为独立滚动容器与固定行高网格布局；
  - 净化 macOS 系统字体目录扫描逻辑，新增 `/System/Library/Fonts/Supplemental` 扫描，严格校验字体文件扩展名并过滤子目录名、隐藏字体及符号/Emoji 干扰项。
* **彻底修复 Windows 11 & macOS 添加专属应用后行内预编辑异常（拼音跑到候选框顶部或两边都不显示）**：
  - 修复读取 `weasel.custom.yaml` / `squirrel.custom.yaml` / `default.custom.yaml` 时将未显式设置的 `inline_preedit` 错误默认成 `false` 的缺陷，改为自动继承全局 `style.inline_preedit`；
  - 优化保存策略：与全局设置一致时不写入冗余覆写键；在 Windows 小狼毫全局关闭行内预编辑（`false`）时，禁止写入冲突的 `app_options/*/inline_preedit: true`，彻底根除小狼毫 TSF 与候选框服务端脱节导致光标与候选框顶部均不显示字母的 Bug；
  - 在 macOS 鼠须管下改为按需输出原生 `no_inline: true` / `inline: true`，避免透传无效键污染 librime 会话；
  - 修复点击运行中应用胶囊及常用预设胶囊时硬编码关闭行内预编辑的问题。
* **移除「应用专属规则」页面重复的「保存并部署」按钮**：统一使用全局顶栏「保存并部署」，保持全站交互一致。

---

## v0.3.4

* 🐧 **Linux (Fcitx5-Rime) 特定应用专属规则 (`app_options`) 彻底修复**：
  - **打通 Fcitx5 专属配置映射**：修复原先将应用规则误写入 `default.custom.yaml` 导致 Fcitx5 读取空配置的缺陷；现已按照 `fcitx5-rime` 底层规范自动生成标准 `fcitx5.custom.yaml`、用户目录 `fcitx5.yaml` 及预编译的 `build/fcitx5.yaml`；
  - **精准匹配程序名与自动去冗**：自动过滤 Linux 程序名称中多余的 `.exe` 后缀，保证与 Fcitx5 窗口 `program` 标识（如 `mate-terminal`、`firefox-esr`、`code`）100% 精准匹配，实现打开终端或特定应用自动切换为西文直接输入字母；
  - **共享输入状态智能防坑提示**：明确指导并排查 Fcitx5 全局“共享输入状态”，避免多应用间输入法中英状态相互污染。
* 🚀 **全平台（Windows / Linux / macOS）特定应用专属行为交互革新**：
  - **智能实时探测运行中应用**：
    - Linux 下自动枚举活动进程并关联桌面 `.desktop` 与窗口名；
    - Windows 下自动过滤系统底层后台服务（`svchost.exe`、`csrss.exe`、`dwm.exe` 等干扰项），精准捕获前台真实运行的桌面 GUI 软件；
    - 顶部以动态绿点胶囊实时展示当前运行应用，支持 **一键点击免输入直接添加** 专属规则；
  - **输入框智能联想与自动容错**：配备 Datalist 智能下拉补全；在 Windows 下输入程序名未填 `.exe` 时自动规范补全；
  - **跨平台实用指南折叠栏**：内置 Linux（`xprop WM_CLASS`）、Windows（任务管理器详细信息标签）、macOS（Bundle ID）的进程名精准获取指南；
  - **持久化布尔值安全防丢**：修复当应用规则项设为 `false`（如关闭英文模式或关闭行内预编辑）时重新载入被误清空的隐患，显式输出标准布尔值。
* 📚 **扩展词库与字表挂载开关持久化与双向联动 Bug 根除**：
  - **彻底解决词库开关状态还原与串扰**：深入重构 `import_tables` 词库表名解析与回写引擎，彻底解决导入外部自定义词库时导致扩展词库开关被联动误关、以及开关修改保存部署后自动还原的严重问题；
  - **行内注释与格式高保真解析**：修复 `parse_import_table_line` 对注释前缀处理的逻辑缺陷，杜绝行内注释中的 `#` 导致词库名解析断裂；
  - **表单去重与容错保护**：自动净化 `import_tables` 列表，清除重复项与多余空行，确保扩展词库与用户自定义外挂词库各自独立精准持久化。
* 🪟 **Linux (Debian / MATE 等) 文件夹及文件选择器弹出未置顶问题修复**：
  - **GTK 原生对话框深度重构**：全面重构 Linux 下的同步目录选择器（`pick_sync_folder`）与词库文件选择器（`import_dict_file_dialog`）；
  - **显式置顶与焦点夺取**：显式声明 `set_keep_above(True)`、`set_modal(True)`、`set_position(CENTER)` 并调用 `present()` 强行索取焦点与置顶，彻底根除子进程弹窗被桌面管理器防焦点抢占机制降到任务栏下方或失去焦点的糟糕体验；
  - **双重平滑兜底**：在极简 Linux 环境缺失 GTK 时平滑降级调用带 `--modal` 参数的 Zenity。
* ⌨️ **双拼方案下输入特性界面与布局体验精细化**：
  - **双拼特性自适应隐藏**：在切换为双拼方案（如小鹤双拼、微软双拼等）时，自动屏蔽不兼容的全拼拼音运算与模糊音开关，保持界面聚焦干净；
  - **按钮布局人体工学优化**：将「设为默认方案」按钮位置调整至右侧与启用开关并列，简化交互动线；
  - **拼音提示排版优化**：修复候选词旁拼音提示开关状态文案排版（由竖排改为工整横排）。

---

## v0.3.3

* 🐧 **Linux (Fedora KDE 45 等) 原生输入方案精准识别与探测**：
  - **清除硬编码误报**：彻底清除本地调试路径与对“雾凇拼音”的无条件硬编码兜底；
  - **系统共享目录纳入方案池**：自动扫描 Linux 系统标准方案共享目录（`/usr/share/rime-data/`、`/usr/local/share/rime-data/`、`/usr/share/rime/`），精准识别原生经典朙月拼音（`luna_pinyin`）及系统实际挂载的主方案；
  - **多级递进探测链**：构建 `default.custom.yaml` ➔ 用户 `default.yaml` ➔ `build/default.yaml` ➔ 系统共享 `default.yaml` ➔ 用户/系统目录下真实存在方案 ➔ 官方标准朙月拼音的精准解析链条，仪表盘与状态栏准确显示当前真实方案。
* ⚡ **彻底解决「打字统计」界面点击卡死挂起 Bug**：
  - **后台全异步线程调度**：将打字统计数据与状态查询重构为 `async fn`，并由 `tauri::async_runtime::spawn_blocking` 独立工作池执行，杜绝在 Tauri 主线程上运行重 IO 操作；
  - **轻量状态探测**：移除原先在查询统计状态时全量运行整个重量级统一配置解析的冗余行为，改为轻量即时文件检测；
  - **跨平台重载/部署指令精准适配**：针对 Linux 环境精准调用 `fcitx5-remote -r`（配置重载）与 `rime_deployer --build`，彻底解决旧版向 Linux 部署器发送 Windows 专属 `/deploy` 参数引发的异常挂起与超时循环。
* 🎨 **外观与皮肤全平台高对比度与自适应排版优化**：
  - **系统字体库对比度修复**：修复字体库网格按钮在浅色/亮色模式下白底白字看不清的问题，全面采用自适应高对比语义颜色变量；
  - **平台原生字体智能推荐**：Linux 下自动推荐展示 Linux 常用开源优质字体（思源黑体、Noto Sans CJK SC、Source Han Sans CN、文泉驿微米黑、DejaVu Sans、Noto Sans Mono、霞鹜文楷等），macOS 下推荐展示苹方等原生字体；
  - **彻底根除断字折行**：为“拼音/释义字号 (comment_font_point)”、状态徽章“系统原生”、“12 pt”以及“行内预编辑”徽章“已开启 · 嵌入光标处”添加强制防换行与弹性间距，彻底消除“生”、“处”、“pt”孤字掉行问题。

---

## v0.3.2

* 🛡️ **彻底解决万象拼音选项重启丢失问题 (Issue #3)**：
  - **杜绝 YAML Duplicate Key 根因**：全面重构方案开关定制逻辑，采用 `BTreeMap<usize, u64>` 严格按索引去重与升序写入 `switches/@{idx}/reset` 补丁，彻底消除 `wanxiang_lite` 等子方案因回退索引撞车产生重复 key 引发 `serde_yaml` 反序列化报错并丢失配置的缺陷；
  - **动态继承与子方案匹配优化**：针对万象各变体子方案（`wanxiang_lite`, `wanxiang_pro` 等）引入向上继承扫描与精准 fallback 映射表，支持万象拼音多选开关组（如声调显示、简繁转换、生僻字超级提示等）完整解析与无损保存；
  - **脏配置自动自愈防护**：新增 `clean_duplicate_yaml_keys` 历史 YAML 自动修复过滤器，在读取外部或旧版产生的脏配置文件时自动自愈保留最新值，防止反序列化中断。
* 🧠 **修复白霜拼音（rime_frost）Octagram 语法模型保存**：
  - 补齐白霜拼音专属定制补丁中的语言模型写入逻辑，勾选开启 Octagram 上下文语言模型时自动挂载上下文长句预测配置并自适应默认词模型，重启不再复位。
* 🐧 🍎 **全平台（Linux / macOS / Windows）宿主环境与 UI 深度适配**：
  - **宿主框架精准识别与动态呈现**：仪表盘与状态栏根据运行系统动态识别并呈现实际 Rime 宿主（Linux 显示 **中州韵 (fcitx5-rime / ibus-rime)**，macOS 显示 **鼠须管 (Squirrel)**，Windows 显示 **小狼毫 (Weasel)**），告别原固定显示“小狼毫”的认知困扰；
  - **用户目录一键直达**：主仪表盘与各设置页增加快捷「打开用户目录」与「打开系统程序目录」交互，方便用户直接查阅或复制方案词库文件；
  - **特定应用模式 (`app_options`) 跨平台预设**：应用专属模块根据操作系统自适应推荐预设（Linux 下自动提供 Terminal, bash, zsh, vim, code, alacritty, kitty 等规则；macOS 下自适应 Terminal, iTerm2 等规则；Windows 下保持 cmd, powershell 等规则）；
  - **外观皮肤系统感知**：外观管理与配置同步模块根据宿主自动匹配 `weasel.custom.yaml`（小狼毫）、`squirrel.custom.yaml`（鼠须管）及系统专属配置，界面文案动态适配。

---

## v0.3.1

* 🛡️ **彻底解决皮肤配色 YAML 转义缺陷 (Issue #1)**：
  - **双引号与特殊字符严格转义**：修复上游皮肤 `author` 或 `name` 字段（如薄荷输入法 `Mintimate <"Mintimate's Blog">`）含有双引号时产生非法 YAML 破坏小狼毫配置导致全量失效的严重缺陷；
  - **写入前语法合法性自检拦截**：新增 `validate_yaml` 语法校验机制，在任何配置文件落盘前预检，阻断非法语法并弹出清晰报错，坚决杜绝坏配置落盘破坏输入法环境。
* 📊 **打字统计全平台支持与「一键极简开启」体验**：
  - **一键部署并自动重新部署**：无需翻找系统目录、手动复制文件或修改方案配置，在「打字统计」界面点击「一键开启打字统计」，系统全自动安装轻量本地采集脚本（`input_stats.lua`）、自动为启用的主方案挂载补丁并触发静默重新部署；
  - **纯本地离线隐私安全**：仅在文字候选上屏时本地累积字数，绝不收集按键序列与输入内容；
  - **全平台动态路径适配**：彻底重构底层路径解析，原生支持 Windows、macOS（鼠须管）与 Linux（Fcitx5 / IBus）跨平台环境；
  - **丰富可视化看板**：提供今日/7天/30天/累计字数卡片、近 30 天每日打字柱状图及最近 12 周活跃度热力图。
* 🍎 **macOS Universal 2 通用二进制支持（通吃 Intel + Apple Silicon）**：
  - 官方发布采用 Universal 通用架构 DMG 镜像，单镜像原生适配 Apple Silicon (M1/M2/M3/M4) 系列芯片与 Intel (x86_64) CPU，老款 Mac 与黑苹果用户免转译即装即用。
* 🐧 **Linux ARM64 (树莓派 3/4/5 等单板机) 官方构建支持**：
  - 官方 GitHub Actions CI 新增 Linux ARM64 构建流水线，为基于 64 位 Raspberry Pi OS、Ubuntu ARM64 等单板计算机环境提供原生 `.deb` 与 `.AppImage` 安装包。

---

## v0.3.0

* 🚀 **WeaselTune 全新升级为 RimeTune 跨平台配置中心**：
  - 从原专属 Windows 小狼毫工具蜕变为统一的 **RimeTune** 中州韵输入法全平台配置中心；
  - 底层路径归一化重构，保障跨环境一致性。
* 🧠 **万象拼音 Octagram 上下文语言模型完整支持**：
  - **自动扫描与识别**：后端底层自动扫描 Rime 用户目录下所有 `*.gram` 语言模型文件（如万象官方 `wanxiang-lts-zh-hans.gram`），自动提取模型标识与文件大小，并在系统仪表盘以专属诊断卡片直观呈现；
  - **零破坏补丁自动挂载**：遵循 Rime 原生规范，开启时结构化写入 `grammar/language`、`grammar/collocation_max_length`、`grammar/collocation_min_length` 及 `translator/contextual_suggestions: false` 补丁，关闭时安全卸载，彻底打通万象方案的长句预测能力；
  - **科学调校搭配长度**：根据万象官方推荐调优基准，将搭配最大长度滑块科学收拢至 `2~8` 范围并明确标注 **`推荐 5~6 词 (万象官方基准)`**，在获得极佳整句命中率的同时彻底规避长句输入卡顿掉帧。
* 🐞 **彻底解决 Caps Lock 锁定后触发输入法及退格卡死 Bug**：
  - **补全 Rime 切换键定义**：修复了在生成 `default.custom.yaml` 的 `ascii_composer/switch_key` 块时缺失 `Caps_Lock` 定义的缺陷，防止整块字典覆盖导致输入法 Caps Lock 绑定置空；
  - **打通经典大写锁定与动作控制**：后端与界面全面打通 `Caps_Lock`（默认 `clear`）与 `good_old_caps_lock` 开关，确保开启大写锁定时清空未完成拼音并直通西文，彻底杜绝状态异常与退格乱删卡死；
  - **交互界面可配置**：在「快捷按键」模块增加 Caps Lock 切换行为下拉选择框，并提供防坑说明。
* 🌐 **彻底修复同步备份目录多语言编码乱码问题**：
  - **消除终端默认编码污染**：重构底层目录选择器与词库导入文件选择器的跨进程通信管道，路径在底层按 UTF-8 十六进制字节传递并安全解码；
  - **全球系统语言与代码页兼容**：彻底免疫 Windows 各版本、日文系统语言包或不同 ANSI/OEM 代码页（如 CP936/CP932）干扰，选择中文目录（如 `E:\同步目录\`）不再发生乱码。
* 🎨 **主题皮肤功能增强与 Win11 原生风格支持**：
  - **支持 Win11 强调色指示条 (`hilited_mark_color`)**：完整支持并解析 Win11 输入法经典的侧边高亮强调色条，内置 Win11 浅色与 Win11 暗色两套高质量皮肤预设；
  - **一键导出皮肤 YAML**：外观界面新增「导出皮肤 YAML」功能，支持将当前选中的任意皮肤一键导出为标准的 Rime YAML 配置并复制到剪贴板，方便跨设备迁移与社区分享；
  - **新增实时打字测试框**：在外观界面顶部提供即时输入测试框，无需切换外部应用即可随时呼出输入法，直观验证候选框排版、圆角、字体、中英切换及 Caps Lock 行为。
* ⚡ **双拼自定义短语智能识别与管理 (`custom_phrase_double.txt`)**：
  - **方案自动推导匹配**：检测到当前方案为双拼方案（如小鹤双拼、自然码双拼、微软双拼等）时，自动优先匹配加载 `custom_phrase_double.txt`，遵循 Rime 双拼两键成音规范，杜绝全拼短语编码冲突；
  - **双轨短语切换器**：在短语界面提供「全拼短语 (`custom_phrase.txt`)」与「双拼短语 (`custom_phrase_double.txt`)」一键切换，清晰展示各文件词条统计与「当前生效」推荐徽章；
  - **自动初始化与外设联动**：文件未生成时添加或保存自动生成合规模板；文件管理器定位与外部编辑器编辑精准指向对应文件。
* 🛡️ **全局进程互斥防重入与部署遮罩**：
  - **全局原子进程互斥锁**：防止连续点击导致多个部署程序并发争抢词库文件锁引发的无响应死锁；
  - **异步超时与模态遮罩**：部署与同步命令改走异步线程调度，设置 45 秒超时上限并注入无窗口标志；重新部署期间展示高保真全屏半透明防重入遮罩，锁定操作按钮，彻底杜绝系统未响应与白屏退出。
