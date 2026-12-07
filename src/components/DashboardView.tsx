import React, { useState } from 'react';
import { EnvironmentStatus, DeployResult } from '../types';
import { CheckCircle2, AlertTriangle, RefreshCw, Folder, Cpu, Sparkles, BookOpen, FolderOpen, Download, Copy, Check } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';

interface DashboardViewProps {
  env: EnvironmentStatus | null;
  loading: boolean;
  onRefreshEnv: () => void;
  onDeploy: () => void;
  deploying: boolean;
  lastDeployResult: DeployResult | null;
  onNavigate: (tab: string) => void;
  enableGrammar?: boolean;
  activeGrammarModel?: string;
}

export const DashboardView: React.FC<DashboardViewProps> = ({
  env,
  loading,
  onRefreshEnv,
  onDeploy,
  deploying,
  lastDeployResult,
  onNavigate,
  enableGrammar = false,
  activeGrammarModel = '',
}) => {
  const [openingDir, setOpeningDir] = useState(false);
  const [installingPlugins, setInstallingPlugins] = useState(false);
  const [pluginInstallMsg, setPluginInstallMsg] = useState<{ success: boolean; text: string } | null>(null);
  const [copiedCmd, setCopiedCmd] = useState(false);

  const handleInstallPlugins = async () => {
    setInstallingPlugins(true);
    setPluginInstallMsg(null);
    try {
      const res = await invoke<string>('install_linux_plugins');
      setPluginInstallMsg({ success: true, text: res });
      onRefreshEnv();
    } catch (err: any) {
      setPluginInstallMsg({ success: false, text: err?.toString() || '安装失败' });
    } finally {
      setInstallingPlugins(false);
    }
  };

  const handleCopyCmd = () => {
    if (env?.linux_install_command) {
      navigator.clipboard.writeText(env.linux_install_command);
      setCopiedCmd(true);
      setTimeout(() => setCopiedCmd(false), 2500);
    }
  };

  const handleOpenDir = async () => {
    if (!env?.rime_user_dir) return;
    try {
      setOpeningDir(true);
      await invoke('open_in_explorer', { path: env.rime_user_dir });
    } catch (err) {
      console.error('打开用户目录失败:', err);
    } finally {
      setTimeout(() => setOpeningDir(false), 500);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '22px' }}>
      {/* 顶部主横幅 Banner */}
      <div
        style={{
          background: 'var(--hero-banner-bg)',
          borderRadius: '16px',
          border: '1px solid var(--hero-banner-border)',
          padding: '26px',
          boxShadow: 'var(--panel-shadow)',
        }}
      >
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', flexWrap: 'wrap', gap: '16px' }}>
          <div>
            <div style={{ display: 'flex', alignItems: 'center', gap: '10px', marginBottom: '10px' }}>
              <span style={{ fontSize: '22px', fontWeight: 800, color: 'var(--text-main)', letterSpacing: '-0.3px' }}>
                {env?.host_display_name ? `${env.host_display_name}配置中心` : 'Rime 配置中心'}
              </span>
              <span
                style={{
                  fontSize: '12px',
                  fontWeight: 700,
                  padding: '3px 10px',
                  borderRadius: '14px',
                  backgroundColor: 'var(--accent-glow)',
                  color: 'var(--accent)',
                  border: '1px solid var(--border-accent)',
                }}
              >
                Rime 原生补丁模式
              </span>
            </div>
            <p style={{ color: 'var(--text-muted)', fontSize: '14px', maxWidth: '680px', lineHeight: '1.6' }}>
              安全同步 {env?.host_display_name || 'Rime'} 原生补丁（<span className="mono" style={{ color: 'var(--accent)', fontWeight: 600 }}>*.custom.yaml</span>）。不修改底层文件，升级词库防覆盖；修改后一键静默重新部署，无需手动重启输入法！
            </p>
          </div>

          <div style={{ display: 'flex', gap: '10px', alignItems: 'center' }}>
            <button
              onClick={onRefreshEnv}
              disabled={loading}
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '8px',
                padding: '11px 16px',
                borderRadius: '8px',
                backgroundColor: 'var(--bg-elevated)',
                border: '1px solid var(--border)',
                color: 'var(--text-main)',
                fontSize: '13px',
                fontWeight: 600,
                cursor: loading ? 'not-allowed' : 'pointer',
                transition: 'all 0.2s',
              }}
              title={`重新检测 ${env?.host_display_name || 'Rime'} 安装与用户环境`}
            >
              <RefreshCw size={15} className={loading ? 'spin' : ''} />
              重新检测
            </button>

            <button
              onClick={onDeploy}
              disabled={deploying || !env?.weasel_installed}
              className="btn-primary"
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '8px',
                padding: '11px 20px',
                borderRadius: '8px',
                fontSize: '14px',
                fontWeight: 700,
                cursor: deploying ? 'not-allowed' : 'pointer',
                opacity: deploying ? 0.7 : 1,
              }}
            >
              <RefreshCw size={16} className={deploying ? 'spin' : ''} />
              {deploying ? '正在静默部署中...' : '一键重新部署'}
            </button>
          </div>
        </div>

        {/* 部署反馈横幅 */}
        {lastDeployResult && (
          <div
            style={{
              marginTop: '18px',
              padding: '12px 16px',
              borderRadius: '8px',
              fontSize: '13px',
              fontWeight: 500,
              display: 'flex',
              alignItems: 'center',
              gap: '10px',
              backgroundColor: lastDeployResult.success ? 'rgba(52, 211, 153, 0.15)' : 'rgba(244, 63, 94, 0.15)',
              border: `1px solid ${lastDeployResult.success ? 'rgba(52, 211, 153, 0.4)' : 'rgba(244, 63, 94, 0.4)'}`,
              color: lastDeployResult.success ? '#34d399' : '#f43f5e',
            }}
          >
            {lastDeployResult.success ? <CheckCircle2 size={18} /> : <AlertTriangle size={18} />}
            <span>{lastDeployResult.message}</span>
          </div>
        )}
      </div>

      {/* 状态诊断卡片网格 (高对比度、清晰字体) */}
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(260px, 1fr))', gap: '16px' }}>
        {/* 输入法宿主 */}
        <div
          className="glass-panel glow-card"
          style={{ padding: '20px', borderRadius: '14px', display: 'flex', flexDirection: 'column', gap: '10px' }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', color: 'var(--text-dim)', fontSize: '13px', fontWeight: 600 }}>
              <Cpu size={18} color="#38bdf8" />
              <span>{env?.host_name || '中州韵 (Rime)'}</span>
            </div>
            {env?.weasel_installed ? (
              <span style={{ color: '#34d399', fontSize: '13px', fontWeight: 700, display: 'flex', alignItems: 'center', gap: '4px' }}>
                <CheckCircle2 size={15} /> 已就绪
              </span>
            ) : (
              <span style={{ color: '#fbbf24', fontSize: '13px', fontWeight: 700, display: 'flex', alignItems: 'center', gap: '4px' }}>
                <AlertTriangle size={15} /> 未检测到
              </span>
            )}
          </div>
          <div style={{ fontSize: '18px', fontWeight: 700, color: 'var(--text-main)' }}>
            版本: {env?.weasel_version || (env?.weasel_installed ? '已就绪' : '未就绪')}
          </div>
          <div style={{ fontSize: '12px', color: 'var(--text-dim)', wordBreak: 'break-all' }} className="mono">
            {env?.weasel_root || env?.deployer_path || '系统默认路径'}
          </div>
          {env?.platform === 'linux' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '8px', marginTop: '6px' }}>
              <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap' }}>
                <span
                  style={{
                    fontSize: '11px',
                    padding: '2px 8px',
                    borderRadius: '4px',
                    backgroundColor: env?.is_lua_available ? 'rgba(52, 211, 153, 0.15)' : 'rgba(239, 68, 68, 0.15)',
                    color: env?.is_lua_available ? '#34d399' : '#f87171',
                    border: `1px solid ${env?.is_lua_available ? 'rgba(52, 211, 153, 0.3)' : 'rgba(239, 68, 68, 0.3)'}`,
                  }}
                >
                  {env?.is_lua_available ? '✓ librime-lua 扩展就绪' : '✗ 缺少 librime-lua'}
                </span>
                <span
                  style={{
                    fontSize: '11px',
                    padding: '2px 8px',
                    borderRadius: '4px',
                    backgroundColor: env?.is_octagram_available ? 'rgba(52, 211, 153, 0.15)' : 'rgba(239, 68, 68, 0.15)',
                    color: env?.is_octagram_available ? '#34d399' : '#f87171',
                    border: `1px solid ${env?.is_octagram_available ? 'rgba(52, 211, 153, 0.3)' : 'rgba(239, 68, 68, 0.3)'}`,
                  }}
                >
                  {env?.is_octagram_available ? '✓ Octagram 语言模型就绪' : '✗ 缺少 librime-octagram'}
                </span>
                <span
                  style={{
                    fontSize: '11px',
                    padding: '2px 8px',
                    borderRadius: '4px',
                    backgroundColor: env?.is_opencc_available ? 'rgba(52, 211, 153, 0.15)' : 'rgba(239, 68, 68, 0.15)',
                    color: env?.is_opencc_available ? '#34d399' : '#f87171',
                    border: `1px solid ${env?.is_opencc_available ? 'rgba(52, 211, 153, 0.3)' : 'rgba(239, 68, 68, 0.3)'}`,
                  }}
                >
                  {env?.is_opencc_available ? '✓ OpenCC 工具就绪' : '✗ 缺少 opencc-tools'}
                </span>
              </div>

              {(!env?.is_lua_available || !env?.is_octagram_available || !env?.is_opencc_available) ? (
                <div
                  style={{
                    marginTop: '6px',
                    padding: '10px 12px',
                    borderRadius: '8px',
                    backgroundColor: 'rgba(239, 68, 68, 0.1)',
                    border: '1px solid rgba(239, 68, 68, 0.25)',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: '8px',
                  }}
                >
                  <div style={{ fontSize: '12px', color: '#f87171', lineHeight: '1.5' }}>
                    ⚠️ 检测到系统缺少 Linux Rime 必备插件与工具（导致词典释义、打字统计、Emoji 表情或语言模型无法工作）。
                  </div>
                  <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', alignItems: 'center' }}>
                    <button
                      onClick={handleInstallPlugins}
                      disabled={installingPlugins}
                      style={{
                        display: 'inline-flex',
                        alignItems: 'center',
                        gap: '6px',
                        padding: '6px 12px',
                        borderRadius: '6px',
                        fontSize: '12px',
                        fontWeight: 700,
                        backgroundColor: '#ef4444',
                        color: '#fff',
                        border: 'none',
                        cursor: installingPlugins ? 'not-allowed' : 'pointer',
                        opacity: installingPlugins ? 0.7 : 1,
                      }}
                    >
                      <Download size={14} className={installingPlugins ? 'spin' : ''} />
                      {installingPlugins ? '正在调起授权安装...' : '一键安装缺失插件与工具'}
                    </button>
                    {env?.linux_install_command && (
                      <button
                        onClick={handleCopyCmd}
                        style={{
                          display: 'inline-flex',
                          alignItems: 'center',
                          gap: '5px',
                          padding: '6px 10px',
                          borderRadius: '6px',
                          fontSize: '12px',
                          fontWeight: 600,
                          backgroundColor: 'var(--bg-elevated)',
                          color: 'var(--text-main)',
                          border: '1px solid var(--border)',
                          cursor: 'pointer',
                        }}
                        title={env.linux_install_command}
                      >
                        {copiedCmd ? <Check size={14} color="#34d399" /> : <Copy size={14} />}
                        {copiedCmd ? '已复制命令' : '复制终端安装命令'}
                      </button>
                    )}
                  </div>
                  {pluginInstallMsg && (
                    <div
                      style={{
                        fontSize: '12px',
                        color: pluginInstallMsg.success ? '#34d399' : '#f87171',
                      }}
                    >
                      {pluginInstallMsg.text}
                    </div>
                  )}
                </div>
              ) : (
                <div
                  style={{
                    marginTop: '6px',
                    padding: '8px 12px',
                    borderRadius: '8px',
                    backgroundColor: 'rgba(52, 211, 153, 0.08)',
                    border: '1px solid rgba(52, 211, 153, 0.2)',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: '6px',
                  }}
                >
                  <div style={{ fontSize: '12px', color: '#34d399', display: 'flex', alignItems: 'center', gap: '6px' }}>
                    <Check size={14} /> Linux Rime 插件及周边依赖已全部就绪（支持词典释义、打字统计与语言模型）。
                  </div>
                  <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', alignItems: 'center' }}>
                    <button
                      onClick={handleInstallPlugins}
                      disabled={installingPlugins}
                      style={{
                        display: 'inline-flex',
                        alignItems: 'center',
                        gap: '6px',
                        padding: '4px 10px',
                        borderRadius: '6px',
                        fontSize: '11px',
                        fontWeight: 600,
                        backgroundColor: 'var(--bg-elevated)',
                        color: 'var(--text-main)',
                        border: '1px solid var(--border)',
                        cursor: installingPlugins ? 'not-allowed' : 'pointer',
                        opacity: installingPlugins ? 0.7 : 1,
                      }}
                    >
                      <Download size={13} className={installingPlugins ? 'spin' : ''} />
                      {installingPlugins ? '正在重新检查...' : '重新检测 / 修复组件'}
                    </button>
                    {env?.linux_install_command && (
                      <button
                        onClick={handleCopyCmd}
                        style={{
                          display: 'inline-flex',
                          alignItems: 'center',
                          gap: '5px',
                          padding: '4px 10px',
                          borderRadius: '6px',
                          fontSize: '11px',
                          fontWeight: 600,
                          backgroundColor: 'var(--bg-elevated)',
                          color: 'var(--text-dim)',
                          border: '1px solid var(--border)',
                          cursor: 'pointer',
                        }}
                        title={env.linux_install_command}
                      >
                        {copiedCmd ? <Check size={13} color="#34d399" /> : <Copy size={13} />}
                        {copiedCmd ? '已复制命令' : '复制安装命令'}
                      </button>
                    )}
                  </div>
                  {pluginInstallMsg && (
                    <div
                      style={{
                        fontSize: '11px',
                        color: pluginInstallMsg.success ? '#34d399' : '#f87171',
                      }}
                    >
                      {pluginInstallMsg.text}
                    </div>
                  )}
                </div>
              )}
            </div>
          )}
        </div>

        {/* 方案状态 */}
        <div
          className="glass-panel glow-card"
          style={{ padding: '20px', borderRadius: '14px', display: 'flex', flexDirection: 'column', gap: '10px' }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', color: 'var(--text-dim)', fontSize: '13px', fontWeight: 600 }}>
              <Sparkles size={18} color="#fbbf24" />
              <span>当前主方案</span>
            </div>
            <span style={{ color: '#34d399', fontSize: '13px', fontWeight: 700, display: 'flex', alignItems: 'center', gap: '4px' }}>
              <CheckCircle2 size={15} /> 运行中
            </span>
          </div>
          <div style={{ fontSize: '18px', fontWeight: 700, color: 'var(--text-main)' }}>
            {env?.active_schema_name || '朙月拼音'}
          </div>
          <div style={{ fontSize: '12px', color: 'var(--text-dim)' }} className="mono">
            schema_id: {env?.active_schema_id || 'luna_pinyin'}
          </div>
        </div>

        {/* 用户目录与补丁 */}
        <div
          className="glass-panel glow-card"
          style={{ padding: '20px', borderRadius: '14px', display: 'flex', flexDirection: 'column', gap: '10px' }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', color: 'var(--text-dim)', fontSize: '13px', fontWeight: 600 }}>
              <Folder size={18} color="#c084fc" />
              <span>Rime 用户补丁配置</span>
            </div>
            <span style={{ color: '#34d399', fontSize: '13px', fontWeight: 700, display: 'flex', alignItems: 'center', gap: '4px' }}>
              {env?.patch_files_found.length || 0} 个有效补丁
            </span>
          </div>
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '8px' }}>
            <div style={{ fontSize: '13px', color: 'var(--text-muted)', wordBreak: 'break-all', flex: 1 }} className="mono">
              {env?.rime_user_dir}
            </div>
            <button
              onClick={handleOpenDir}
              disabled={openingDir || !env?.rime_user_dir}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '5px',
                padding: '4px 10px',
                borderRadius: '6px',
                fontSize: '12px',
                fontWeight: 600,
                backgroundColor: 'rgba(192, 132, 252, 0.15)',
                color: '#c084fc',
                border: '1px solid rgba(192, 132, 252, 0.3)',
                cursor: 'pointer',
                whiteSpace: 'nowrap',
                transition: 'all 0.15s',
              }}
              title="在系统文件管理器中直接打开 Rime 用户目录（方便复制方案或词典文件）"
            >
              <FolderOpen size={14} />
              {openingDir ? '正在打开...' : '打开目录'}
            </button>
          </div>
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: '6px', marginTop: '4px' }}>
            {env?.patch_files_found.map((p) => (
              <span
                key={p}
                style={{
                  fontSize: '11px',
                  fontWeight: 600,
                  padding: '3px 8px',
                  borderRadius: '4px',
                  backgroundColor: 'var(--bg-tertiary)',
                  color: 'var(--accent)',
                  border: '1px solid var(--border)',
                }}
              >
                {p}
              </span>
            ))}
          </div>
        </div>

        {/* 词库与自定义短语状态 */}
        <div
          className="glass-panel glow-card"
          style={{ padding: '20px', borderRadius: '14px', display: 'flex', flexDirection: 'column', gap: '10px' }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', color: 'var(--text-dim)', fontSize: '13px', fontWeight: 600 }}>
              <BookOpen size={18} color="#34d399" />
              <span>自定义短语词库</span>
            </div>
            <span style={{ color: '#34d399', fontSize: '13px', fontWeight: 700, display: 'flex', alignItems: 'center', gap: '4px' }}>
              <CheckCircle2 size={15} /> 已加载
            </span>
          </div>
          <div style={{ fontSize: '18px', fontWeight: 700, color: 'var(--text-main)' }}>
            {env?.total_phrases_count ?? 157} 条短语
          </div>
          <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
            已从 <span className="mono" style={{ color: '#fbbf24' }}>{env?.recommended_phrase_file || 'custom_phrase.txt'}</span> 准确识别
          </div>
        </div>

        {/* 本地语言模型诊断卡片 */}
        {env?.available_grammar_models && env.available_grammar_models.length > 0 && (() => {
          const normalizedActive = activeGrammarModel.trim().replace(/\.gram$/i, '').toLowerCase();
          const activeModelObj = enableGrammar
            ? env.available_grammar_models.find(
                (m) =>
                  m.name.toLowerCase() === normalizedActive ||
                  m.filename.toLowerCase() === activeGrammarModel.trim().toLowerCase()
              )
            : undefined;
          const displayActiveName = enableGrammar
            ? activeModelObj?.filename || (activeGrammarModel.trim() ? `${activeGrammarModel.trim()}.gram` : '')
            : '';

          return (
            <div
              className="glass-panel glow-card"
              style={{ padding: '20px', borderRadius: '14px', display: 'flex', flexDirection: 'column', gap: '10px' }}
            >
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '8px' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', color: 'var(--text-dim)', fontSize: '13px', fontWeight: 600 }}>
                  <Cpu size={18} color="var(--accent)" />
                  <span>Octagram 语言模型</span>
                </div>
                {enableGrammar && displayActiveName ? (
                  <span style={{ color: '#22c55e', fontSize: '12px', fontWeight: 700, display: 'flex', alignItems: 'center', gap: '4px' }}>
                    <CheckCircle2 size={14} /> 已启用 · 共 {env.available_grammar_models.length} 个
                  </span>
                ) : (
                  <span style={{ color: 'var(--text-dim)', fontSize: '12px', fontWeight: 600 }}>
                    未启用 · 本地 {env.available_grammar_models.length} 个
                  </span>
                )}
              </div>

              {/* 当前正在使用的模型主展示 */}
              <div style={{ fontSize: '16px', fontWeight: 700, color: 'var(--text-main)', wordBreak: 'break-all' }}>
                {enableGrammar && displayActiveName ? displayActiveName : '当前未启用语言模型'}
              </div>

              {/* 本地已识别模型清单，明确标出当前正在使用哪一个 */}
              <div style={{ display: 'flex', flexDirection: 'column', gap: '6px', marginTop: '2px' }}>
                {env.available_grammar_models.map((m) => {
                  const isInUse =
                    enableGrammar &&
                    (m.name.toLowerCase() === normalizedActive ||
                      m.filename.toLowerCase() === activeGrammarModel.trim().toLowerCase());
                  return (
                    <div
                      key={m.name}
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'space-between',
                        gap: '8px',
                        padding: '6px 10px',
                        borderRadius: '8px',
                        backgroundColor: isInUse ? 'var(--accent-glow)' : 'var(--bg-tertiary)',
                        border: isInUse ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                        fontSize: '12px',
                      }}
                    >
                      <span
                        className="mono"
                        style={{
                          color: isInUse ? 'var(--accent)' : 'var(--text-primary)',
                          fontWeight: isInUse ? 700 : 500,
                          overflow: 'hidden',
                          textOverflow: 'ellipsis',
                          whiteSpace: 'nowrap',
                        }}
                        title={m.filename}
                      >
                        {m.filename}
                      </span>
                      <div style={{ display: 'inline-flex', alignItems: 'center', gap: '6px', flexShrink: 0 }}>
                        <span style={{ fontSize: '11px', color: 'var(--text-dim)' }}>{m.size_formatted}</span>
                        {isInUse ? (
                          <span
                            style={{
                              fontSize: '10px',
                              fontWeight: 700,
                              padding: '1px 6px',
                              borderRadius: '4px',
                              backgroundColor: 'rgba(52, 211, 153, 0.18)',
                              color: 'var(--accent-green)',
                            }}
                          >
                            使用中
                          </span>
                        ) : (
                          <span
                            style={{
                              fontSize: '10px',
                              fontWeight: 600,
                              padding: '1px 6px',
                              borderRadius: '4px',
                              backgroundColor: 'var(--bg-elevated)',
                              color: 'var(--text-dim)',
                            }}
                          >
                            已就绪
                          </span>
                        )}
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>
          );
        })()}
      </div>

      {/* 快捷配置引导入口 */}
      <div className="glass-panel" style={{ borderRadius: '16px', padding: '24px' }}>
        <div style={{ fontSize: '16px', fontWeight: 700, marginBottom: '16px', color: 'var(--text-main)' }}>
          快速调整中心
        </div>
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(220px, 1fr))', gap: '14px' }}>
          <button
            onClick={() => onNavigate('appearance')}
            style={{
              padding: '16px',
              borderRadius: '10px',
              backgroundColor: 'var(--bg-tertiary)',
              border: '1px solid var(--border)',
              color: 'var(--text-main)',
              textAlign: 'left',
              cursor: 'pointer',
              transition: 'all 0.2s',
            }}
            className="glow-card"
          >
            <div style={{ fontWeight: 700, fontSize: '14px', marginBottom: '6px', color: '#38bdf8' }}>🎨 外观与皮肤</div>
            <div style={{ fontSize: '13px', color: 'var(--text-muted)', lineHeight: '1.5' }}>横竖排、字号、圆角及高保真实时候选框模拟</div>
          </button>

          <button
            onClick={() => onNavigate('rime_ice')}
            style={{
              padding: '16px',
              borderRadius: '10px',
              backgroundColor: 'var(--bg-tertiary)',
              border: '1px solid var(--border)',
              color: 'var(--text-main)',
              textAlign: 'left',
              cursor: 'pointer',
              transition: 'all 0.2s',
            }}
            className="glow-card"
          >
            <div style={{ fontWeight: 700, fontSize: '14px', marginBottom: '6px', color: '#34d399' }}>⚙ 方案特性与词库定制</div>
            <div style={{ fontSize: '13px', color: 'var(--text-muted)', lineHeight: '1.5' }}>方案特性微调、词库挂载、模糊音运算及输入扩展</div>
          </button>

          <button
            onClick={() => onNavigate('keys')}
            style={{
              padding: '16px',
              borderRadius: '10px',
              backgroundColor: 'var(--bg-tertiary)',
              border: '1px solid var(--border)',
              color: 'var(--text-main)',
              textAlign: 'left',
              cursor: 'pointer',
              transition: 'all 0.2s',
            }}
            className="glow-card"
          >
            <div style={{ fontWeight: 700, fontSize: '14px', marginBottom: '6px', color: '#a78bfa' }}>⌨ 翻页按键多选</div>
            <div style={{ fontSize: '13px', color: 'var(--text-muted)', lineHeight: '1.5' }}>支持同时勾选逗号句号、减号等号、方括号翻页</div>
          </button>

          <button
            onClick={() => onNavigate('phrases')}
            style={{
              padding: '16px',
              borderRadius: '10px',
              backgroundColor: 'var(--bg-tertiary)',
              border: '1px solid var(--border)',
              color: 'var(--text-main)',
              textAlign: 'left',
              cursor: 'pointer',
              transition: 'all 0.2s',
            }}
            className="glow-card"
          >
            <div style={{ fontWeight: 700, fontSize: '14px', marginBottom: '6px', color: '#fbbf24' }}>📚 自定义短语检索</div>
            <div style={{ fontSize: '13px', color: 'var(--text-muted)', lineHeight: '1.5' }}>支持按编码/汉字搜索过滤、添加与批量导出</div>
          </button>
        </div>
      </div>
    </div>
  );
};
