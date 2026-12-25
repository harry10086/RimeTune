import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import {
  EnvironmentStatus,
  UnifiedFullConfig,
  ColorSchemeItem,
  CustomPhraseItem,
  BackupSnapshot,
  DeployResult,
  DiffItem,
  UpdateCheckResult,
  UpdateDownloadProgress,
  UpdateInstallResult,
} from './types';
import { DashboardView } from './components/DashboardView';
import { AppearanceView } from './components/AppearanceView';
import { RimeIceView } from './components/RimeIceView';
import { KeysView } from './components/KeysView';
import { PhrasesView } from './components/PhrasesView';
import { AppRulesView } from './components/AppRulesView';
import { BackupDiffView } from './components/BackupDiffView';
import { StatsView } from './components/StatsView';
import { SchemaStoreView } from './components/SchemaStoreView';
import {
  LayoutDashboard,
  Palette,
  Sparkles,
  SlidersHorizontal,
  Download,
  Keyboard,
  BookA,
  Monitor,
  History,
  RefreshCw,
  Save,
  CheckCircle2,
  AlertCircle,
  Sun,
  Moon,
  ExternalLink,
  ArrowUpCircle,
  X,
} from 'lucide-react';

function GithubIcon({ size = 18 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor">
      <path fillRule="evenodd" clipRule="evenodd" d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0112 6.844c.85.004 1.705.115 2.504.337 1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0022 12.017C22 6.484 17.522 2 12 2z" />
    </svg>
  );
}

export function App() {
  const [activeTab, setActiveTab] = useState('dashboard');
  const [loading, setLoading] = useState(true);
  const [env, setEnv] = useState<EnvironmentStatus | null>(null);
  const [config, setConfig] = useState<UnifiedFullConfig | null>(null);
  const [phrases, setPhrases] = useState<CustomPhraseItem[]>([]);
  const [activePhraseFile, setActivePhraseFile] = useState<string>('custom_phrase.txt');
  const [snapshots, setSnapshots] = useState<BackupSnapshot[]>([]);
  const [defaultSchemes, setDefaultSchemes] = useState<ColorSchemeItem[]>([]);

  const [saving, setSaving] = useState(false);
  const [deploying, setDeploying] = useState(false);
  const [deployCount, setDeployCount] = useState(0);
  const [toastMessage, setToastMessage] = useState<{ text: string; type: 'success' | 'error' } | null>(null);
  const [lastDeployResult, setLastDeployResult] = useState<DeployResult | null>(null);

  // 检查更新状态
  const IGNORED_UPDATE_KEY = 'rimetune_ignored_update_version';
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updateModalData, setUpdateModalData] = useState<UpdateCheckResult | null>(null);
  const [availableUpdate, setAvailableUpdate] = useState<UpdateCheckResult | null>(null);
  const [downloadingUpdate, setDownloadingUpdate] = useState(false);
  const [updateProgress, setUpdateProgress] = useState<UpdateDownloadProgress | null>(null);
  const [updateDownloadError, setUpdateDownloadError] = useState<string | null>(null);

  // 主题模式管理 (暗黑 / 亮色)
  const [theme, setTheme] = useState<'dark' | 'light'>(() => {
    const saved = localStorage.getItem('weaseltune_theme');
    if (saved === 'light' || saved === 'dark') return saved;
    return window.matchMedia?.('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
  });

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
    localStorage.setItem('weaseltune_theme', theme);
  }, [theme]);

  const toggleTheme = () => {
    setTheme((prev) => (prev === 'dark' ? 'light' : 'dark'));
  };

  const openExternalUrl = async (url: string) => {
    try {
      const { openUrl } = await import('@tauri-apps/plugin-opener');
      await openUrl(url);
    } catch {
      window.open(url, '_blank');
    }
  };

  const handleCheckUpdate = async () => {
    if (checkingUpdate) return;
    setCheckingUpdate(true);
    setUpdateDownloadError(null);
    setUpdateProgress(null);
    try {
      const res = await invoke<UpdateCheckResult>('check_for_updates');
      if (res.has_update) {
        setAvailableUpdate(res);
      } else {
        setAvailableUpdate(null);
      }
      setUpdateModalData(res);
    } catch (err: any) {
      showToast(typeof err === 'string' ? err : '检查更新失败，请检查网络连接', 'error');
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleDownloadAndInstallUpdate = async () => {
    if (!updateModalData?.download_url || !updateModalData?.asset_name || downloadingUpdate) return;
    setDownloadingUpdate(true);
    setUpdateDownloadError(null);
    setUpdateProgress({
      stage: 'downloading',
      downloaded_bytes: 0,
      total_bytes: updateModalData.asset_size || 0,
      percent: 0,
      message: `正在准备下载 ${updateModalData.asset_name}...`,
    });

    let unlisten: (() => void) | null = null;
    try {
      unlisten = await listen<UpdateDownloadProgress>('update-download-progress', (event) => {
        setUpdateProgress(event.payload);
      });

      const res = await invoke<UpdateInstallResult>('download_and_install_update', {
        downloadUrl: updateModalData.download_url,
        assetName: updateModalData.asset_name,
        latestVersion: updateModalData.latest_version,
      });

      showToast(res.message, 'success');
      if (!res.auto_restarting) {
        setDownloadingUpdate(false);
      }
    } catch (err: any) {
      const msg = typeof err === 'string' ? err : '自动下载更新失败，请尝试前往 GitHub 手动下载';
      setUpdateDownloadError(msg);
      setDownloadingUpdate(false);
    } finally {
      if (unlisten) {
        unlisten();
      }
    }
  };

  // 启动时静默自动检查新版本（延迟 1.5 秒避免阻塞首屏加载）
  useEffect(() => {
    let cancelled = false;
    const timer = window.setTimeout(async () => {
      try {
        const res = await invoke<UpdateCheckResult>('check_for_updates');
        if (cancelled || !res.has_update) return;
        setAvailableUpdate(res);
        const ignoredVersion = localStorage.getItem(IGNORED_UPDATE_KEY);
        if (ignoredVersion !== res.latest_version) {
          setUpdateModalData(res);
        }
      } catch {
        // 离线或网络异常时静默忽略，不弹出错误提示打扰用户
      }
    }, 1500);

    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, []);

  const showToast = (text: string, type: 'success' | 'error' = 'success') => {
    setToastMessage({ text, type });
    setTimeout(() => setToastMessage(null), 4000);
  };

  // 加载环境与配置数据
  const loadInitialData = async () => {
    setLoading(true);
    try {
      // 1. 获取环境状态 (无需传测试路径)
      const envRes = await invoke<EnvironmentStatus>('get_environment_status');
      setEnv(envRes);

      // 2. 获取全量配置
      const cfgRes = await invoke<UnifiedFullConfig>('get_full_config', {
        userDir: envRes.rime_user_dir,
      });
      setConfig(cfgRes);

      // 2.5 获取出厂默认皮肤配置（用于外观重置）
      try {
        const defSchemes = await invoke<ColorSchemeItem[]>('get_default_preset_schemes', {
          userDir: envRes.rime_user_dir,
        });
        setDefaultSchemes(defSchemes);
      } catch (e) {
        console.warn('获取默认皮肤失败，使用当前皮肤列表替代', e);
        setDefaultSchemes(cfgRes.preset_schemes || []);
      }

      // 3. 获取自定义短语（智能识别双拼文件或全拼文件）
      const initialPhraseFile = envRes.recommended_phrase_file || (envRes.is_double_pinyin ? 'custom_phrase_double.txt' : 'custom_phrase.txt');
      setActivePhraseFile(initialPhraseFile);
      const [phraseItems, , activeFile] = await invoke<[CustomPhraseItem[], string[], string]>('get_custom_phrases', {
        userDir: envRes.rime_user_dir,
        fileName: initialPhraseFile,
        schemaId: envRes.active_schema_id,
      });
      setPhrases(phraseItems);
      if (activeFile) {
        setActivePhraseFile(activeFile);
      }

      // 4. 获取快照列表
      const snaps = await invoke<BackupSnapshot[]>('list_backup_snapshots', {
        userDir: envRes.rime_user_dir,
      });
      setSnapshots(snaps);
    } catch (err: any) {
      console.warn('Tauri IPC 加载回退', err);
      const mockEnv: EnvironmentStatus = {
        platform: 'windows',
        host_id: 'weasel',
        host_name: '小狼毫 (Weasel)',
        host_display_name: '小狼毫',
        custom_filename: 'weasel.custom.yaml',
        weasel_installed: true,
        weasel_version: '0.17.0',
        weasel_root: 'C:\\Program Files\\Rime\\weasel-0.17.0',
        deployer_path: 'C:\\Program Files\\Rime\\weasel-0.17.0\\WeaselDeployer.exe',
        rime_user_dir: 'C:\\Users\\Harry\\AppData\\Roaming\\Rime',
        is_rime_ice_detected: true,
        active_schema_id: 'rime_ice',
        active_schema_name: '雾凇拼音',
        patch_files_found: ['default.custom.yaml', 'rime_ice.custom.yaml', 'weasel.custom.yaml'],
        total_phrases_count: 157,
      };
      setEnv(mockEnv);

      setConfig({
        style: {
          horizontal: true,
          page_size: 5,
          color_scheme: 'nord',
          font_face: 'Microsoft YaHei UI',
          font_point: 14,
          corner_radius: 8,
          border_width: 1,
          inline_preedit: true,
          display_tray_icon: false,
          show_notifications: true,
          global_ascii: false,
          shadow_radius: 0,
        },
        preset_schemes: [
          {
            id: 'nord',
            name: '远山雪 · Nord (推荐)',
            author: 'Mirtle',
            back_color: '#ECEFF4',
            text_color: '#2E3440',
            label_color: '#4C566A',
            candidate_text_color: '#2E3440',
            hilited_text_color: '#ECEFF4',
            hilited_back_color: '#88C0D0',
            border_color: '#D8DEE9',
            comment_text_color: '#D08770',
          },
          {
            id: 'purity_of_form',
            name: '纯粹 · Purity 白',
            author: 'rime-ice',
            back_color: '#FFFFFF',
            text_color: '#2C3E50',
            label_color: '#7F8C8D',
            candidate_text_color: '#2C3E50',
            hilited_text_color: '#FFFFFF',
            hilited_back_color: '#3498DB',
            border_color: '#E2E8F0',
            comment_text_color: '#95A5A6',
          },
        ],
        app_options: [
          { app_name: 'cmd.exe', ascii_mode: true, inline_preedit: false },
          { app_name: 'powershell.exe', ascii_mode: true, inline_preedit: false },
          { app_name: 'windowsterminal.exe', ascii_mode: true, inline_preedit: false },
        ],
        key_bindings: {
          page_up_down_keys: ['comma_period', 'minus_equal'],
          caps_lock: 'clear',
          shift_l: 'inline_ascii',
          shift_r: 'commit_code',
          control_l: 'noop',
          control_r: 'noop',
          good_old_caps_lock: true,
        },
        fuzzy_pinyin: {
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
        },
        rime_ice_toggles: {
          emoji: false,
          traditionalization: false,
          full_shape: false,
          ascii_punct: false,
          search_single_char: false,
          spelling_hints: false,
          dict_comment: true,
          dict_comment_chinese_to_english: true,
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
          enable_user_dict: true,
          enable_long_word_filter: true,
          reduce_english_mode: 'custom',
          pin_cand_rules: [
            { code: 'd', candidates: '的' },
            { code: 'm', candidates: '吗 嘛' },
            { code: 'hm', candidates: '后面' },
          ],
        },
        schemas: [
          {
            id: 'rime_ice',
            name: '雾凇拼音',
            enabled: true,
            description: '现代汉语拼音方案，内置精准词库',
            file_path: 'C:\\Users\\Harry\\AppData\\Roaming\\Rime\\rime_ice.schema.yaml',
          },
        ],
        dict_files: [
          {
            name: 'custom_phrase.txt',
            relative_path: 'custom_phrase.txt',
            full_path: 'C:\\Users\\Harry\\AppData\\Roaming\\Rime\\custom_phrase.txt',
            size_kb: 4.8,
            description: '用户自定义短语与快捷输入文本（单字、短语、特殊符号）',
            is_user_dict: true,
          },
          {
            name: '8105.dict.yaml',
            relative_path: 'cn_dicts/8105.dict.yaml',
            full_path: 'C:\\Users\\Harry\\AppData\\Roaming\\Rime\\cn_dicts\\8105.dict.yaml',
            size_kb: 120.5,
            description: '通用规范汉字表常用字 (8105 字)',
            is_user_dict: false,
          },
          {
            name: 'base.dict.yaml',
            relative_path: 'cn_dicts/base.dict.yaml',
            full_path: 'C:\\Users\\Harry\\AppData\\Roaming\\Rime\\cn_dicts\\base.dict.yaml',
            size_kb: 1850.2,
            description: '核心汉语基础词库（高频现代词）',
            is_user_dict: false,
          },
        ],
        custom_dicts: [],
      });
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadInitialData();
  }, []);

  // 保存补丁并按需重新部署
  const handleSaveAndDeploy = async (autoDeploy: boolean) => {
    if (!config || !env || saving || deploying) return;
    if (autoDeploy) {
      setDeploying(true);
    } else {
      setSaving(true);
    }

    try {
      // 在「外观与皮肤」/「应用专属规则」页保存时，仅写入前端配置文件（weasel.custom.yaml / squirrel.custom.yaml / fcitx5.custom.yaml），
      // 不重写 default.custom.yaml / wanxiang.custom.yaml 等方案补丁，避免覆盖用户在 Ctrl+~ 中切换的开关状态
      const onlyWeasel = activeTab === 'appearance' || activeTab === 'app_rules';

      // 联动保存自定义短语：若在短语页面修改未单独保存，在此一同写入当前激活的短语文件
      if (!onlyWeasel && phrases && phrases.length > 0) {
        try {
          const fileToSave = activePhraseFile || env.recommended_phrase_file || 'custom_phrase.txt';
          await invoke('save_phrases', {
            userDir: env.rime_user_dir,
            items: phrases,
            fileName: fileToSave,
            schemaId: env.active_schema_id,
          });
        } catch (phraseErr) {
          console.warn('Auto-saving phrases during deployment failed:', phraseErr);
        }
      }

      const res = await invoke<DeployResult>('save_config_and_deploy', {
        userDir: env.rime_user_dir,
        config,
        autoDeploy,
        onlyWeasel,
      });
      setLastDeployResult(res);
      showToast(res.message, res.success ? 'success' : 'error');
      setDeployCount((c) => c + 1);

      // 刷新环境状态与全量配置（确保当前主方案、补丁及各特性开关即时同步）
      try {
        const [refreshedEnv, refreshedConfig] = await Promise.all([
          invoke<EnvironmentStatus>('get_environment_status'),
          invoke<UnifiedFullConfig>('get_full_config', { userDir: env.rime_user_dir }),
        ]);
        setEnv(refreshedEnv);
        if (refreshedConfig) {
          setConfig(refreshedConfig);
        }
      } catch (e) {
        console.warn('Refresh environment status failed:', e);
      }

      // 刷新快照列表
      const snaps = await invoke<BackupSnapshot[]>('list_backup_snapshots', {
        userDir: env.rime_user_dir,
      });
      setSnapshots(snaps);
    } catch (err: any) {
      showToast(`保存失败: ${err}`, 'error');
    } finally {
      setSaving(false);
      setDeploying(false);
    }
  };

  // 单独触发静默部署（默认自动关联最新配置保存，防止未存草稿被部署回滚覆盖）
  const handleDeployOnly = async () => {
    if (config) {
      await handleSaveAndDeploy(true);
      return;
    }
    if (!env || saving || deploying) return;
    setDeploying(true);
    try {
      const res = await invoke<DeployResult>('trigger_weasel_deploy', {
        deployerPath: env.deployer_path || null,
      });
      setLastDeployResult(res);
      showToast(res.message, res.success ? 'success' : 'error');
      setDeployCount((c) => c + 1);

      // 刷新环境状态
      try {
        const refreshedEnv = await invoke<EnvironmentStatus>('get_environment_status');
        setEnv(refreshedEnv);
      } catch (e) {
        console.warn('Refresh environment status failed:', e);
      }
    } catch (err: any) {
      showToast(`部署异常: ${err}`, 'error');
    } finally {
      setDeploying(false);
    }
  };

  // 保存自定义短语（支持指定 custom_phrase_double.txt 或 custom_phrase.txt）
  const handleSavePhrases = async (items: CustomPhraseItem[], targetFileName?: string) => {
    if (!env || saving || deploying) return;
    const fileToSave = targetFileName || activePhraseFile || env.recommended_phrase_file || 'custom_phrase.txt';
    setSaving(true);
    try {
      await invoke('save_phrases', {
        userDir: env.rime_user_dir,
        items,
        fileName: fileToSave,
        schemaId: env.active_schema_id,
      });
      setPhrases(items);
      setActivePhraseFile(fileToSave);
      showToast(`自定义短语已成功安全写入 ${fileToSave}！`);
    } catch (err: any) {
      showToast(`保存短语失败: ${err}`, 'error');
    } finally {
      setSaving(false);
    }
  };

  // 快照回滚
  const handleRestoreSnapshot = async (id: string) => {
    if (!env) return;
    if (!confirm(`确定要将所有配置还原至备份快照 [${id}] 吗？\n\n• 还原前会自动创建一次紧急快照\n• 自动校验 YAML 并修复失效的方案列表\n• 还原完成后自动重新部署`)) {
      return;
    }
    try {
      const msg = await invoke<string>('restore_backup_snapshot', {
        userDir: env.rime_user_dir,
        snapshotId: id,
        autoDeploy: true,
      });
      showToast(msg);
      await loadInitialData();
    } catch (err: any) {
      showToast(`还原失败: ${err}`, 'error');
    }
  };

  // 手动创建快照
  const handleCreateSnapshot = async (note: string) => {
    if (!env) return;
    try {
      const snapName = await invoke<string>('create_manual_backup', {
        userDir: env.rime_user_dir,
        note: note || null,
      });
      showToast(`已成功创建快照: ${snapName}`);
      const snaps = await invoke<BackupSnapshot[]>('list_backup_snapshots', {
        userDir: env.rime_user_dir,
      });
      setSnapshots(snaps);
    } catch (err: any) {
      showToast(`快照创建失败: ${err}`, 'error');
    }
  };

  // 获取快照 Diff
  const handleFetchDiff = async (id: string): Promise<DiffItem[]> => {
    if (!env) return [];
    try {
      return await invoke<DiffItem[]>('get_snapshot_diff', {
        userDir: env.rime_user_dir,
        snapshotId: id,
      });
    } catch {
      return [];
    }
  };

  // 用户自定义调色更新当前皮肤
  const handleSchemeChange = (updatedScheme: ColorSchemeItem) => {
    setConfig((prev) => {
      if (!prev) return prev;
      const exists = prev.preset_schemes.some((s) => s.id === updatedScheme.id);
      const newSchemes = exists
        ? prev.preset_schemes.map((s) => (s.id === updatedScheme.id ? updatedScheme : s))
        : [updatedScheme, ...prev.preset_schemes];
      const followLight =
        !prev.style.color_scheme_dark ||
        prev.style.color_scheme_dark === prev.style.color_scheme;
      return {
        ...prev,
        preset_schemes: newSchemes,
        style: {
          ...prev.style,
          color_scheme: updatedScheme.id,
          ...(followLight ? { color_scheme_dark: updatedScheme.id } : {}),
        },
      };
    });
  };

  const navItems = [
    { id: 'dashboard', label: '仪表盘', icon: LayoutDashboard },
    { id: 'schema_store', label: '方案下载与更新', icon: Download },
    { id: 'rime_ice', label: '方案与词库', icon: Sparkles },
    { id: 'schema_features', label: '方案特性开关', icon: SlidersHorizontal },
    { id: 'appearance', label: '外观与皮肤', icon: Palette },
    { id: 'keys', label: '输入行为与按键', icon: Keyboard },
    { id: 'phrases', label: '自定义短语', icon: BookA },
    { id: 'app_rules', label: '应用专属规则', icon: Monitor },
    { id: 'backups', label: '配置备份与恢复', icon: History },
  ];

  return (
    <div style={{ display: 'flex', height: '100vh', width: '100vw', backgroundColor: 'var(--bg-primary)' }}>
      {/* 左侧侧边栏 */}
      <aside
        style={{
          width: '260px',
          borderRight: '1px solid var(--border)',
          backgroundColor: 'var(--bg-secondary)',
          display: 'flex',
          flexDirection: 'column',
          flexShrink: 0,
        }}
      >
        {/* 产品 Brand */}
        <div
          style={{
            padding: '20px 16px',
            borderBottom: '1px solid var(--border)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            gap: '10px',
          }}
        >
          <img
            src="/Rime_logo.svg"
            alt="Rime Logo"
            style={{
              width: '32px',
              height: '32px',
              objectFit: 'contain',
              boxShadow: '0 2px 10px rgba(0, 0, 0, 0.2)',
            }}
          />
          <span style={{ fontSize: '18px', fontWeight: 800, color: 'var(--text-main)', letterSpacing: '-0.3px' }}>
            RimeTune
          </span>
          <button
            onClick={() => openExternalUrl('https://github.com/harry10086/RimeTune')}
            title="访问项目主页 (GitHub)"
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '4px',
              background: 'transparent',
              border: 'none',
              cursor: 'pointer',
              color: 'var(--text-muted)',
              padding: '4px 6px',
              borderRadius: '6px',
              transition: 'all 0.2s',
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.color = 'var(--text-main)';
              e.currentTarget.style.background = 'var(--bg-subtle)';
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.color = 'var(--text-muted)';
              e.currentTarget.style.background = 'transparent';
            }}
          >
            <GithubIcon size={17} />
            <ExternalLink size={12} />
          </button>
        </div>

        {/* 导航菜单 */}
        <nav style={{ padding: '16px 12px', display: 'flex', flexDirection: 'column', gap: '6px', flex: 1 }}>
          {navItems.map((item) => {
            const Icon = item.icon;
            const isActive = activeTab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => setActiveTab(item.id)}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: '12px',
                  padding: '12px 16px',
                  borderRadius: '10px',
                  backgroundColor: isActive ? 'var(--accent-glow)' : 'transparent',
                  color: isActive ? 'var(--accent)' : 'var(--text-muted)',
                  border: isActive ? '1px solid var(--border-accent)' : '1px solid transparent',
                  fontSize: '14px',
                  fontWeight: isActive ? 700 : 500,
                  cursor: 'pointer',
                  textAlign: 'left',
                  transition: 'all 0.15s ease',
                }}
              >
                <Icon size={18} />
                <span>{item.label}</span>
              </button>
            );
          })}
        </nav>

        {/* 底部环境状态标识与检查更新 */}
        <div style={{ padding: '16px 18px', borderTop: '1px solid var(--border)', fontSize: '12px', color: 'var(--text-dim)', display: 'flex', flexDirection: 'column', gap: '12px' }}>
          <div>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '6px' }}>
              <span style={{ width: '9px', height: '9px', borderRadius: '50%', backgroundColor: env?.weasel_installed ? '#34d399' : '#f43f5e' }} />
              <span style={{ color: 'var(--text-main)', fontWeight: 600 }}>
                {env?.host_display_name || 'Rime'} {env?.weasel_version || (env?.weasel_installed ? '已就绪' : '未就绪')}
              </span>
            </div>
            <div className="mono" style={{ fontSize: '11px', color: 'var(--text-muted)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
              主方案: {env?.active_schema_name || '朙月拼音'}
            </div>
          </div>

          <button
            type="button"
            onClick={() => {
              if (availableUpdate?.has_update) {
                setUpdateModalData(availableUpdate);
              } else {
                handleCheckUpdate();
              }
            }}
            disabled={checkingUpdate}
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              gap: '6px',
              width: '100%',
              padding: '8px 12px',
              borderRadius: '8px',
              backgroundColor: availableUpdate?.has_update ? 'rgba(56, 189, 248, 0.14)' : 'var(--bg-tertiary)',
              border: availableUpdate?.has_update ? '1px solid rgba(56, 189, 248, 0.5)' : '1px solid var(--border)',
              color: availableUpdate?.has_update ? 'var(--accent)' : 'var(--text-main)',
              fontSize: '12px',
              fontWeight: 600,
              cursor: checkingUpdate ? 'not-allowed' : 'pointer',
              opacity: checkingUpdate ? 0.7 : 1,
              transition: 'all 0.15s ease',
            }}
          >
            <ArrowUpCircle size={14} color="var(--accent)" />
            <span>
              {checkingUpdate
                ? '正在检查更新...'
                : availableUpdate?.has_update
                  ? `发现新版本 v${availableUpdate.latest_version}`
                  : '检查软件更新'}
            </span>
            {availableUpdate?.has_update && (
              <span
                style={{
                  width: '7px',
                  height: '7px',
                  borderRadius: '50%',
                  backgroundColor: '#f43f5e',
                  flexShrink: 0,
                }}
              />
            )}
          </button>
        </div>
      </aside>

      {/* 右侧主工作区 */}
      <main style={{ flex: 1, display: 'flex', flexDirection: 'column', overflow: 'hidden' }}>
        {/* 顶部全局动作栏 */}
        <header
          style={{
            height: '68px',
            borderBottom: '1px solid var(--border)',
            backgroundColor: 'var(--bg-secondary)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            padding: '0 28px',
            flexShrink: 0,
          }}
        >
          <div style={{ fontSize: '16px', fontWeight: 700, color: 'var(--text-main)' }}>
            {navItems.find((n) => n.id === activeTab)?.label}
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
            {/* 主题切换按钮 */}
            <button
              type="button"
              onClick={toggleTheme}
              title={theme === 'dark' ? '切换至亮色模式 (日间)' : '切换至暗黑模式 (夜间)'}
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '6px',
                padding: '8px 12px',
                borderRadius: '8px',
                backgroundColor: 'var(--bg-tertiary)',
                border: '1px solid var(--border)',
                color: 'var(--text-main)',
                fontSize: '13px',
                fontWeight: 600,
                cursor: 'pointer',
                transition: 'all 0.2s ease',
              }}
            >
              {theme === 'dark' ? (
                <>
                  <Sun size={15} color="#fbbf24" />
                  <span style={{ fontSize: '12px' }}>亮色</span>
                </>
              ) : (
                <>
                  <Moon size={15} color="#0284c7" />
                  <span style={{ fontSize: '12px' }}>暗黑</span>
                </>
              )}
            </button>

            {/* 保存配置按钮 */}
            <button
              onClick={() => handleSaveAndDeploy(false)}
              disabled={saving || deploying || !config}
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '8px',
                padding: '9px 16px',
                borderRadius: '8px',
                backgroundColor: 'var(--bg-tertiary)',
                border: '1px solid var(--border)',
                color: 'var(--text-main)',
                fontSize: '13px',
                fontWeight: 600,
                cursor: (saving || deploying) ? 'not-allowed' : 'pointer',
                opacity: (saving || deploying) ? 0.6 : 1,
              }}
            >
              <Save size={16} /> 仅保存补丁
            </button>

            {/* 保存并静默重新部署按钮 */}
            <button
              onClick={() => handleSaveAndDeploy(true)}
              disabled={saving || deploying || !config || !env?.weasel_installed}
              className="btn-primary"
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '8px',
                padding: '9px 20px',
                borderRadius: '8px',
                fontSize: '13px',
                cursor: (saving || deploying) ? 'not-allowed' : 'pointer',
                opacity: (saving || deploying) ? 0.7 : 1,
              }}
            >
              <RefreshCw size={16} className={(saving || deploying) ? 'spin' : ''} />
              {(saving || deploying) ? '正在部署中...' : '保存并重新部署'}
            </button>
          </div>
        </header>

        {/* 内容滚动画布 */}
        <div style={{ flex: 1, overflowY: 'auto', padding: '28px' }}>
          {loading ? (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', height: '100%', color: '#94a3b8', fontSize: '15px' }}>
              正在加载 Rime 配置...
            </div>
          ) : (
            <>
              {activeTab === 'dashboard' && (
                <div style={{ display: 'flex', flexDirection: 'column', gap: '22px' }}>
                  <DashboardView
                    env={env}
                    loading={loading}
                    onRefreshEnv={loadInitialData}
                    onDeploy={handleDeployOnly}
                    deploying={deploying}
                    lastDeployResult={lastDeployResult}
                    onNavigate={setActiveTab}
                    enableGrammar={Boolean(config?.rime_ice_toggles?.enable_grammar)}
                    activeGrammarModel={config?.rime_ice_toggles?.grammar_model || ''}
                  />
                  <StatsView userDir={env?.rime_user_dir} showToast={showToast} />
                </div>
              )}

              {activeTab === 'appearance' && config && (
                <AppearanceView
                  styleConfig={config.style}
                  presetSchemes={config.preset_schemes}
                  defaultSchemes={defaultSchemes}
                  toggles={config.rime_ice_toggles}
                  env={env}
                  onChange={(newStyle) => setConfig((prev) => prev ? { ...prev, style: newStyle } : prev)}
                  onSchemeChange={handleSchemeChange}
                  onSchemeDelete={(schemeId: string) => {
                    setConfig((prev) => {
                      if (!prev) return prev;
                      const remaining = prev.preset_schemes.filter((s) => s.id !== schemeId);
                      const fallbackId = defaultSchemes[0]?.id || remaining[0]?.id || 'aqua';
                      const nextStyle = { ...prev.style };
                      if (nextStyle.color_scheme === schemeId) {
                        nextStyle.color_scheme = fallbackId;
                      }
                      if (nextStyle.color_scheme_dark === schemeId) {
                        nextStyle.color_scheme_dark = nextStyle.color_scheme;
                      }
                      return {
                        ...prev,
                        style: nextStyle,
                        preset_schemes: remaining,
                      };
                    });
                  }}
                />
              )}

              {(activeTab === 'rime_ice' || activeTab === 'schema_features') && config && (
                <RimeIceView
                  mode={activeTab === 'rime_ice' ? 'schema_dicts' : 'switches'}
                  fuzzy={config.fuzzy_pinyin}
                  toggles={config.rime_ice_toggles}
                  dictFiles={config.dict_files}
                  customDicts={config.custom_dicts || []}
                  customLuaScripts={config.custom_lua_scripts || []}
                  shiEmoji={config.shi_emoji}
                  shiEmojiInstalled={Boolean(config.shi_emoji_installed)}
                  switcherHotkeys={config.key_bindings.switcher_hotkeys}
                  schemas={config.schemas}
                  userDir={env?.rime_user_dir}
                  activeSchemaId={env?.active_schema_id}
                  availableGrammarModels={env?.available_grammar_models}
                  deployCount={deployCount}
                  onFuzzyChange={(newFuzzy) => setConfig((prev) => prev ? { ...prev, fuzzy_pinyin: newFuzzy } : prev)}
                  onTogglesChange={(newToggles) => setConfig((prev) => prev ? { ...prev, rime_ice_toggles: newToggles } : prev)}
                  onCustomDictsChange={(newCustomDicts) => setConfig((prev) => prev ? { ...prev, custom_dicts: newCustomDicts } : prev)}
                  onCustomLuaScriptsChange={(newScripts) => setConfig((prev) => prev ? { ...prev, custom_lua_scripts: newScripts } : prev)}
                  onShiEmojiChange={(newShiEmoji) => setConfig((prev) => prev ? { ...prev, shi_emoji: newShiEmoji } : prev)}
                  onSchemasChange={(newSchemas) => setConfig((prev) => prev ? { ...prev, schemas: newSchemas } : prev)}
                  onNavigateToStore={() => setActiveTab('schema_store')}
                  onRefresh={async () => {
                    if (env?.rime_user_dir) {
                      try {
                        const refreshed = await invoke<UnifiedFullConfig>('get_full_config', { userDir: env.rime_user_dir });
                        setConfig(refreshed);
                      } catch (err) {
                        console.error('Failed to reload config:', err);
                      }
                    }
                  }}
                />
              )}

              {activeTab === 'keys' && config && (
                <KeysView
                  keyBindings={config.key_bindings}
                  schemas={config.schemas}
                  customPunctRules={config.custom_punct_rules || []}
                  onKeyBindingsChange={(newKb) => setConfig((prev) => prev ? { ...prev, key_bindings: newKb } : prev)}
                  onSchemasChange={(newSchemas) => setConfig((prev) => prev ? { ...prev, schemas: newSchemas } : prev)}
                  onCustomPunctRulesChange={(newRules) => setConfig((prev) => prev ? { ...prev, custom_punct_rules: newRules } : prev)}
                />
              )}

              {activeTab === 'phrases' && (
                <PhrasesView
                  phrases={phrases}
                  currentFileName={activePhraseFile}
                  onPhrasesChange={(newPhrases) => setPhrases(newPhrases)}
                  onSavePhrases={handleSavePhrases}
                  onSaveAndDeploy={() => handleSaveAndDeploy(true)}
                  saving={saving}
                  deploying={deploying}
                  userDir={env?.rime_user_dir}
                  activeSchemaId={env?.active_schema_id}
                  activeSchemaName={env?.active_schema_name}
                  recommendedFile={env?.recommended_phrase_file}
                  isDoublePinyin={env?.is_double_pinyin}
                />
              )}

              {activeTab === 'app_rules' && config && (
                <AppRulesView
                  appOptions={config.app_options || []}
                  env={env}
                  onChange={(newOptions) => setConfig((prev) => prev ? { ...prev, app_options: newOptions } : prev)}
                />
              )}

              {activeTab === 'backups' && (
                <BackupDiffView
                  snapshots={snapshots}
                  onRestore={handleRestoreSnapshot}
                  onCreateBackup={handleCreateSnapshot}
                  onFetchDiff={handleFetchDiff}
                  onBundleImported={async () => {
                    await loadInitialData();
                    showToast('配置迁移包已导入并刷新，请点击「保存并重新部署」使其生效！', 'success');
                  }}
                  restoring={saving}
                  userDir={env?.rime_user_dir}
                  deployerPath={env?.deployer_path}
                />
              )}

              {activeTab === 'schema_store' && (
                <SchemaStoreView
                  userDir={env?.rime_user_dir}
                  showToast={showToast}
                  onInstalledOrUpdated={async () => {
                    try {
                      const nextEnv = await invoke<EnvironmentStatus>('get_environment_status');
                      setEnv(nextEnv);
                      if (nextEnv.rime_user_dir) {
                        const refreshed = await invoke<UnifiedFullConfig>('get_full_config', {
                          userDir: nextEnv.rime_user_dir,
                        });
                        setConfig(refreshed);
                      }
                    } catch (err) {
                      console.error('Failed to reload env/config after schema install:', err);
                    }
                  }}
                />
              )}
            </>
          )}
        </div>
      </main>

      {/* 全局重新部署模态防重入遮罩 */}
      {deploying && (
        <div
          style={{
            position: 'fixed',
            top: 0,
            left: 0,
            right: 0,
            bottom: 0,
            backgroundColor: 'rgba(15, 23, 42, 0.75)',
            backdropFilter: 'blur(5px)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            zIndex: 9998,
            animation: 'fadeIn 0.2s ease',
          }}
        >
          <div
            className="glass-panel"
            style={{
              backgroundColor: 'var(--bg-elevated)',
              border: '1px solid var(--border-accent)',
              borderRadius: '20px',
              padding: '36px 44px',
              display: 'flex',
              flexDirection: 'column',
              alignItems: 'center',
              gap: '16px',
              boxShadow: '0 25px 60px rgba(0,0,0,0.4)',
              maxWidth: '440px',
              textAlign: 'center',
            }}
          >
            <div
              style={{
                width: '60px',
                height: '60px',
                borderRadius: '50%',
                backgroundColor: 'var(--accent-glow)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                border: '1px solid var(--border-accent)',
              }}
            >
              <RefreshCw size={28} color="var(--accent)" className="spin" />
            </div>
            <div style={{ fontSize: '18px', fontWeight: 800, color: 'var(--text-main)', letterSpacing: '-0.3px' }}>
              {env?.host_display_name ? `${env.host_display_name} 正在重新部署中` : '输入法正在重新部署中'}
            </div>
            <p style={{ fontSize: '13px', color: 'var(--text-muted)', lineHeight: '1.6', margin: 0 }}>
              正在后台调用 {env?.host_display_name || '输入法'} 编译输入方案、词典索引与拼音映射。<br />
              通常需要 <strong style={{ color: 'var(--text-main)' }}>3 ~ 10 秒</strong>，请耐心等待完成。<br />
              <span style={{ color: '#fbbf24', fontSize: '12px', fontWeight: 600, display: 'inline-block', marginTop: '6px' }}>
                ⚡ 部署过程中窗口已安全保护，无需重复点击
              </span>
            </p>
          </div>
        </div>
      )}

      {/* 检查更新弹窗 */}
      {updateModalData && (
        <div
          style={{
            position: 'fixed',
            top: 0,
            left: 0,
            right: 0,
            bottom: 0,
            backgroundColor: 'rgba(0, 0, 0, 0.65)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            zIndex: 9999,
            backdropFilter: 'blur(4px)',
            animation: 'fadeIn 0.15s ease',
          }}
          onClick={() => setUpdateModalData(null)}
        >
          <div
            style={{
              width: '480px',
              maxWidth: '92vw',
              backgroundColor: 'var(--bg-secondary)',
              border: '1px solid var(--border)',
              borderRadius: '16px',
              padding: '24px',
              boxShadow: '0 20px 50px rgba(0,0,0,0.5)',
              display: 'flex',
              flexDirection: 'column',
              gap: '16px',
            }}
            onClick={(e) => e.stopPropagation()}
          >
            {/* 弹窗头部 */}
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
                <div
                  style={{
                    width: '36px',
                    height: '36px',
                    borderRadius: '10px',
                    backgroundColor: updateModalData.has_update ? 'rgba(56, 189, 248, 0.15)' : 'rgba(52, 211, 153, 0.15)',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    color: updateModalData.has_update ? 'var(--accent)' : '#34d399',
                  }}
                >
                  <ArrowUpCircle size={22} />
                </div>
                <div>
                  <div style={{ fontSize: '16px', fontWeight: 700, color: 'var(--text-main)' }}>
                    {updateModalData.has_update ? '发现 RimeTune 新版本！' : '当前已是最新版本'}
                  </div>
                  <div style={{ fontSize: '12px', color: 'var(--text-muted)' }}>
                    当前版本: v{updateModalData.current_version} · 最新版本: v{updateModalData.latest_version}
                  </div>
                </div>
              </div>
              <button
                type="button"
                disabled={downloadingUpdate}
                onClick={() => {
                  if (!downloadingUpdate) {
                    setUpdateModalData(null);
                    setUpdateDownloadError(null);
                    setUpdateProgress(null);
                  }
                }}
                style={{
                  background: 'none',
                  border: 'none',
                  color: 'var(--text-muted)',
                  cursor: downloadingUpdate ? 'not-allowed' : 'pointer',
                  opacity: downloadingUpdate ? 0.4 : 1,
                  padding: '4px',
                  borderRadius: '6px',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                }}
              >
                <X size={18} />
              </button>
            </div>

            {/* 版本状态与更新说明 */}
            {updateModalData.has_update ? (
              <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
                <div
                  style={{
                    padding: '12px 14px',
                    borderRadius: '10px',
                    backgroundColor: 'rgba(56, 189, 248, 0.08)',
                    border: '1px solid rgba(56, 189, 248, 0.25)',
                    fontSize: '13px',
                    color: 'var(--text-main)',
                    lineHeight: '1.6',
                  }}
                >
                  🎉 GitHub 上已发布最新版本 <strong>v{updateModalData.latest_version}</strong>
                  {updateModalData.download_url
                    ? '，支持一键自动下载安装（内置 GitHub 镜像加速），更新后自动重启生效。'
                    : '，推荐前往下载体验最新功能与修复。'}
                </div>

                {updateModalData.release_notes && (
                  <div>
                    <div style={{ fontSize: '12px', fontWeight: 600, color: 'var(--text-muted)', marginBottom: '6px' }}>
                      更新内容摘要：
                    </div>
                    <div
                      style={{
                        maxHeight: '180px',
                        overflowY: 'auto',
                        padding: '12px',
                        borderRadius: '8px',
                        backgroundColor: 'var(--bg-tertiary)',
                        border: '1px solid var(--border)',
                        fontSize: '12px',
                        color: 'var(--text-main)',
                        whiteSpace: 'pre-wrap',
                        lineHeight: '1.6',
                        fontFamily: 'inherit',
                      }}
                    >
                      {updateModalData.release_notes}
                    </div>
                  </div>
                )}

                {/* 自动下载更新进度条 */}
                {updateProgress && (
                  <div
                    style={{
                      padding: '12px 14px',
                      borderRadius: '10px',
                      backgroundColor: 'var(--bg-tertiary)',
                      border: '1px solid var(--border-accent)',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: '8px',
                    }}
                  >
                    <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: '12px' }}>
                      <span style={{ color: 'var(--text-main)', fontWeight: 600 }}>{updateProgress.message}</span>
                      <span className="mono" style={{ color: 'var(--accent)', fontWeight: 700 }}>
                        {updateProgress.percent}%
                      </span>
                    </div>
                    <div
                      style={{
                        width: '100%',
                        height: '7px',
                        borderRadius: '999px',
                        backgroundColor: 'var(--bg-elevated)',
                        overflow: 'hidden',
                      }}
                    >
                      <div
                        style={{
                          width: `${Math.max(4, updateProgress.percent)}%`,
                          height: '100%',
                          borderRadius: '999px',
                          backgroundColor: updateProgress.stage === 'restarting' || updateProgress.stage === 'done' ? '#34d399' : 'var(--accent)',
                          transition: 'width 0.15s ease',
                        }}
                      />
                    </div>
                  </div>
                )}

                {updateDownloadError && (
                  <div
                    style={{
                      padding: '10px 12px',
                      borderRadius: '8px',
                      backgroundColor: 'rgba(244, 63, 94, 0.1)',
                      border: '1px solid rgba(244, 63, 94, 0.3)',
                      color: '#fb7185',
                      fontSize: '12px',
                      lineHeight: '1.5',
                    }}
                  >
                    ⚠️ {updateDownloadError}
                  </div>
                )}
              </div>
            ) : (
              <div
                style={{
                  padding: '18px',
                  borderRadius: '10px',
                  backgroundColor: 'rgba(52, 211, 153, 0.08)',
                  border: '1px solid rgba(52, 211, 153, 0.25)',
                  fontSize: '13px',
                  color: 'var(--text-main)',
                  lineHeight: '1.6',
                  textAlign: 'center',
                }}
              >
                ✓ 您正在运行最新版本的 RimeTune (v{updateModalData.current_version})，无需更新。
              </div>
            )}

            {/* 操作按钮栏 */}
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '10px', marginTop: '4px', flexWrap: 'wrap' }}>
              <div>
                {updateModalData.has_update && !downloadingUpdate && (
                  <button
                    type="button"
                    onClick={() => {
                      localStorage.setItem(IGNORED_UPDATE_KEY, updateModalData.latest_version);
                      setUpdateModalData(null);
                      showToast(`已暂不自动提醒 v${updateModalData.latest_version}，后续仍可从左下角查看`, 'success');
                    }}
                    style={{
                      padding: '8px 10px',
                      borderRadius: '8px',
                      backgroundColor: 'transparent',
                      border: 'none',
                      color: 'var(--text-muted)',
                      fontSize: '12px',
                      cursor: 'pointer',
                    }}
                  >
                    暂不提醒此版本
                  </button>
                )}
              </div>

              <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                <button
                  type="button"
                  disabled={downloadingUpdate}
                  onClick={() => {
                    setUpdateModalData(null);
                    setUpdateDownloadError(null);
                    setUpdateProgress(null);
                  }}
                  style={{
                    padding: '8px 14px',
                    borderRadius: '8px',
                    backgroundColor: 'var(--bg-tertiary)',
                    border: '1px solid var(--border)',
                    color: 'var(--text-main)',
                    fontSize: '13px',
                    fontWeight: 600,
                    cursor: downloadingUpdate ? 'not-allowed' : 'pointer',
                    opacity: downloadingUpdate ? 0.5 : 1,
                  }}
                >
                  {updateModalData.has_update ? '稍后再说' : '关闭'}
                </button>

                <button
                  type="button"
                  onClick={() => {
                    openExternalUrl(updateModalData.release_url);
                  }}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: '5px',
                    padding: '8px 14px',
                    borderRadius: '8px',
                    backgroundColor: updateModalData.has_update && updateModalData.download_url ? 'var(--bg-tertiary)' : 'var(--accent)',
                    border: updateModalData.has_update && updateModalData.download_url ? '1px solid var(--border)' : 'none',
                    color: updateModalData.has_update && updateModalData.download_url ? 'var(--text-main)' : '#ffffff',
                    fontSize: '13px',
                    fontWeight: 600,
                    cursor: 'pointer',
                  }}
                >
                  <span>{updateModalData.has_update && updateModalData.download_url ? 'GitHub 页面' : '访问 GitHub Release 页面'}</span>
                  <ExternalLink size={14} />
                </button>

                {updateModalData.has_update && updateModalData.download_url && (
                  <button
                    type="button"
                    disabled={downloadingUpdate}
                    onClick={handleDownloadAndInstallUpdate}
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      gap: '6px',
                      padding: '8px 18px',
                      borderRadius: '8px',
                      backgroundColor: 'var(--accent)',
                      border: 'none',
                      color: '#ffffff',
                      fontSize: '13px',
                      fontWeight: 600,
                      cursor: downloadingUpdate ? 'not-allowed' : 'pointer',
                      opacity: downloadingUpdate ? 0.75 : 1,
                      boxShadow: '0 4px 12px rgba(56, 189, 248, 0.3)',
                    }}
                  >
                    <Download size={14} className={downloadingUpdate ? 'spin' : ''} />
                    <span>
                      {downloadingUpdate
                        ? '正在更新...'
                        : updateModalData.asset_size
                          ? `立即自动下载更新 (${(updateModalData.asset_size / (1024 * 1024)).toFixed(1)} MB)`
                          : '立即自动下载更新'}
                    </span>
                  </button>
                )}
              </div>
            </div>
          </div>
        </div>
      )}

      {/* 全局 Toast 通知 */}
      {toastMessage && (
        <div
          style={{
            position: 'fixed',
            bottom: '28px',
            right: '28px',
            padding: '14px 22px',
            borderRadius: '10px',
            backgroundColor: toastMessage.type === 'success' ? '#047857' : '#be123c',
            color: '#ffffff',
            boxShadow: '0 10px 30px rgba(0,0,0,0.5)',
            display: 'flex',
            alignItems: 'center',
            gap: '10px',
            fontSize: '14px',
            fontWeight: 600,
            zIndex: 9999,
          }}
        >
          {toastMessage.type === 'success' ? <CheckCircle2 size={18} /> : <AlertCircle size={18} />}
          <span>{toastMessage.text}</span>
        </div>
      )}
    </div>
  );
}

export default App;
