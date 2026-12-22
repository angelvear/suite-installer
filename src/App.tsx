import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  ArrowUpCircle,
  Check,
  Clock,
  Download,
  ExternalLink,
  FileText,
  Languages,
  Loader2,
  Maximize2,
  Minus,
  Moon,
  Newspaper,
  Play,
  RefreshCw,
  Smartphone,
  Sun,
  Trash2,
  X,
} from "lucide-react";
import { formatBytes, getCopy } from "./i18n";
import { AppStatus, Language, ProgressEvent, ThemeMode } from "./types";

const isTauriRuntime = () =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

function AppIcon({ id }: { id: string }) {
  switch (id) {
    case "widwatch":
      return <Clock size={19} />;
    case "dotnotch":
      return <Smartphone size={19} />;
    case "notes50":
      return <FileText size={19} />;
    case "newsroom":
      return <Newspaper size={19} />;
    default:
      return <Download size={19} />;
  }
}

export default function App() {
  const [theme, setTheme] = useState<ThemeMode>("dark");
  const [lang, setLang] = useState<Language>("es");
  const [apps, setApps] = useState<AppStatus[]>([]);
  const [loading, setLoading] = useState<boolean>(true);
  const [refreshing, setRefreshing] = useState<boolean>(false);
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [silentMode, setSilentMode] = useState<boolean>(true);
  const [busyQueue, setBusyQueue] = useState<boolean>(false);
  const [progressByApp, setProgressByApp] = useState<
    Record<string, ProgressEvent>
  >({});
  const [errorByApp, setErrorByApp] = useState<Record<string, string>>({});
  const [confirmUninstallId, setConfirmUninstallId] = useState<string | null>(
    null
  );

  const t = useMemo(() => getCopy(lang), [lang]);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    document.documentElement.setAttribute(
      "data-runtime",
      isTauriRuntime() ? "tauri" : "web"
    );
  }, [theme]);

  const loadSuite = useCallback(async (isInitial = false) => {
    if (isInitial) {
      setLoading(true);
    } else {
      setRefreshing(true);
    }
    try {
      const data = await invoke<AppStatus[]>("get_suite_status");
      setApps(data);
      if (isInitial) {
        // Pre-select apps that are not installed or have an update available
        const autoSelect = data
          .filter(
            (a) =>
              a.release?.downloadUrl &&
              (!a.installed.installed || a.updateAvailable)
          )
          .map((a) => a.id);
        setSelectedIds(autoSelect);
      }
    } catch (err) {
      console.error("Failed to fetch suite status:", err);
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  }, []);

  useEffect(() => {
    loadSuite(true);
  }, [loadSuite]);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let unlisten: (() => void) | undefined;
    listen<ProgressEvent>("app-progress", (event) => {
      const payload = event.payload;
      setProgressByApp((prev) => ({
        ...prev,
        [payload.appId]: payload,
      }));
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const toggleSelect = (id: string) => {
    if (busyQueue) return;
    setSelectedIds((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
    );
  };

  const selectAll = () => {
    setSelectedIds(
      apps.filter((a) => a.release?.downloadUrl).map((a) => a.id)
    );
  };

  const selectPending = () => {
    setSelectedIds(
      apps
        .filter(
          (a) =>
            a.release?.downloadUrl &&
            (!a.installed.installed || a.updateAvailable)
        )
        .map((a) => a.id)
    );
  };

  const clearSelection = () => {
    setSelectedIds([]);
  };

  const runSingleInstall = async (appItem: AppStatus) => {
    if (!appItem.release?.downloadUrl || !appItem.release.assetName) return;
    setErrorByApp((prev) => {
      const next = { ...prev };
      delete next[appItem.id];
      return next;
    });
    try {
      await invoke("install_app", {
        appId: appItem.id,
        downloadUrl: appItem.release.downloadUrl,
        assetName: appItem.release.assetName,
        installerType: appItem.release.installerType ?? "nsis",
        silent: silentMode,
      });
    } catch (err) {
      const message = typeof err === "string" ? err : String(err);
      setErrorByApp((prev) => ({ ...prev, [appItem.id]: message }));
      setProgressByApp((prev) => {
        const next = { ...prev };
        delete next[appItem.id];
        return next;
      });
    }
  };

  const handleInstallSelected = async () => {
    if (busyQueue || selectedIds.length === 0) return;
    setBusyQueue(true);
    setConfirmUninstallId(null);
    try {
      const targets = apps.filter(
        (a) => selectedIds.includes(a.id) && a.release?.downloadUrl
      );
      for (const appItem of targets) {
        await runSingleInstall(appItem);
      }
      await loadSuite(false);
      // Clear finished progress bars after a short delay
      setTimeout(() => {
        setProgressByApp({});
      }, 1800);
    } finally {
      setBusyQueue(false);
    }
  };

  const handleInstallOne = async (appItem: AppStatus) => {
    if (busyQueue) return;
    setBusyQueue(true);
    setConfirmUninstallId(null);
    try {
      await runSingleInstall(appItem);
      await loadSuite(false);
      setTimeout(() => {
        setProgressByApp((prev) => {
          const next = { ...prev };
          delete next[appItem.id];
          return next;
        });
      }, 1800);
    } finally {
      setBusyQueue(false);
    }
  };

  const handleUninstall = async (appItem: AppStatus) => {
    if (busyQueue) return;
    if (confirmUninstallId !== appItem.id) {
      setConfirmUninstallId(appItem.id);
      return;
    }
    setConfirmUninstallId(null);
    setBusyQueue(true);
    setErrorByApp((prev) => {
      const next = { ...prev };
      delete next[appItem.id];
      return next;
    });
    try {
      await invoke("uninstall_app", {
        appId: appItem.id,
        silent: silentMode,
      });
      await loadSuite(false);
      setTimeout(() => {
        setProgressByApp((prev) => {
          const next = { ...prev };
          delete next[appItem.id];
          return next;
        });
      }, 1500);
    } catch (err) {
      const message = typeof err === "string" ? err : String(err);
      setErrorByApp((prev) => ({ ...prev, [appItem.id]: message }));
      setProgressByApp((prev) => {
        const next = { ...prev };
        delete next[appItem.id];
        return next;
      });
    } finally {
      setBusyQueue(false);
    }
  };

  const handleLaunch = async (appId: string) => {
    try {
      await invoke("launch_app", { appId });
    } catch (err) {
      const message = typeof err === "string" ? err : String(err);
      setErrorByApp((prev) => ({ ...prev, [appId]: message }));
    }
  };

  const handleOpenUrl = async (url: string) => {
    try {
      await invoke("open_external_url", { url });
    } catch (err) {
      console.error(err);
    }
  };

  const installedCount = apps.filter((a) => a.installed.installed).length;
  const updatesCount = apps.filter((a) => a.updateAvailable).length;
  const totalSelectedBytes = apps
    .filter((a) => selectedIds.includes(a.id))
    .reduce((acc, a) => acc + (a.release?.assetSizeBytes ?? 0), 0);

  const minimizeWindow = () => isTauriRuntime() && getCurrentWindow().minimize();
  const toggleMaxWindow = () =>
    isTauriRuntime() && getCurrentWindow().toggleMaximize();
  const closeWindow = () => isTauriRuntime() && getCurrentWindow().close();

  return (
    <div className="app-shell">
      {/* Custom Frameless Titlebar */}
      <header className="titlebar" data-tauri-drag-region>
        <div className="titlebar-brand" data-tauri-drag-region>
          <span className="brand-dot" />
          <span className="brand-title">{t.brandTitle}</span>
          <span className="brand-sep">/</span>
          <span className="brand-sub">{t.brandSubtitle}</span>
        </div>

        <div className="titlebar-controls">
          <button
            className="icon-btn"
            onClick={() => loadSuite(false)}
            disabled={refreshing || busyQueue}
            title={t.refresh}
          >
            <RefreshCw size={13} className={refreshing ? "spin" : ""} />
            <span>{refreshing ? t.refreshing : t.refresh}</span>
          </button>

          <button
            className="icon-btn"
            onClick={() => setLang((l) => (l === "es" ? "en" : "es"))}
            title="ES / EN"
          >
            <Languages size={13} />
            <span>{lang.toUpperCase()}</span>
          </button>

          <button
            className="icon-btn"
            onClick={() => setTheme((m) => (m === "dark" ? "light" : "dark"))}
            title={theme === "dark" ? "Light Glass" : "Dark Glass"}
          >
            {theme === "dark" ? <Sun size={13} /> : <Moon size={13} />}
          </button>

          <button className="win-btn" onClick={minimizeWindow} aria-label="Minimize">
            <Minus size={14} />
          </button>
          <button className="win-btn" onClick={toggleMaxWindow} aria-label="Maximize">
            <Maximize2 size={13} />
          </button>
          <button className="win-btn close" onClick={closeWindow} aria-label="Close">
            <X size={15} />
          </button>
        </div>
      </header>

      {/* Main Content */}
      <main className="main-content">
        <section className="hero-panel">
          <div className="hero-copy">
            <div className="hero-eyebrow">{t.heroEyebrow}</div>
            <h1 className="hero-title">{t.heroTitle}</h1>
            <p className="hero-desc">{t.heroDesc}</p>
          </div>
          <div className="hero-stats">
            <div className="stat-pill">
              <Check size={13} />
              <span>{t.summaryInstalled(installedCount, apps.length || 4)}</span>
            </div>
            {updatesCount > 0 && (
              <div className="stat-pill warn">
                <ArrowUpCircle size={13} />
                <span>{t.summaryUpdates(updatesCount)}</span>
              </div>
            )}
          </div>
        </section>

        {loading ? (
          <div className="loading-state">
            <Loader2 size={24} className="spin" />
            <span>{t.loadingSuite}</span>
          </div>
        ) : (
          <>
            <div className="toolbar">
              <div className="toolbar-group">
                <button
                  className="chip-btn"
                  onClick={selectAll}
                  disabled={busyQueue}
                >
                  {t.selectAll}
                </button>
                <button
                  className="chip-btn"
                  onClick={selectPending}
                  disabled={busyQueue}
                >
                  {t.selectPending}
                </button>
                <button
                  className="chip-btn"
                  onClick={clearSelection}
                  disabled={busyQueue || selectedIds.length === 0}
                >
                  {t.clearSelection}
                </button>
              </div>

              <label className="silent-toggle" title={t.silentModeHint}>
                <input
                  type="checkbox"
                  checked={silentMode}
                  disabled={busyQueue}
                  onChange={(e) => setSilentMode(e.target.checked)}
                />
                <span>{t.silentMode}</span>
              </label>
            </div>

            <section className="apps-grid">
              {apps.map((appItem) => {
                const copy = t.apps[appItem.id] ?? {
                  tagline: appItem.repo,
                  description: "",
                  badge: appItem.category.toUpperCase(),
                };
                const isSelected = selectedIds.includes(appItem.id);
                const progress = progressByApp[appItem.id];
                const appError = errorByApp[appItem.id] || appItem.fetchError;
                const canInstall = Boolean(appItem.release?.downloadUrl);

                let statusLabel = t.statusNotInstalled;
                let statusClass = "";
                if (appItem.fetchError && !appItem.installed.installed) {
                  statusLabel = t.statusError;
                  statusClass = "error";
                } else if (appItem.updateAvailable) {
                  statusLabel = t.statusUpdate;
                  statusClass = "update";
                } else if (appItem.installed.installed) {
                  statusLabel = t.statusInstalled;
                  statusClass = "installed";
                }

                return (
                  <article
                    key={appItem.id}
                    className={`app-card ${isSelected ? "selected" : ""}`}
                  >
                    <div className="app-card-head">
                      <div className="app-card-identity">
                        <button
                          type="button"
                          className={`app-checkbox ${isSelected ? "checked" : ""}`}
                          disabled={!canInstall || busyQueue}
                          onClick={() => toggleSelect(appItem.id)}
                          aria-label={`Select ${appItem.name}`}
                        >
                          {isSelected && <Check size={13} strokeWidth={3} />}
                        </button>

                        <div className="app-icon-tile">
                          <AppIcon id={appItem.id} />
                        </div>

                        <div className="app-title-wrap">
                          <div className="app-title-row">
                            <h2 className="app-name">{appItem.name}</h2>
                            <span className="app-category">{copy.badge}</span>
                          </div>
                          <div className="app-tagline">{copy.tagline}</div>
                        </div>
                      </div>

                      <span className={`status-badge ${statusClass}`}>
                        {statusLabel}
                      </span>
                    </div>

                    <p className="app-desc">{copy.description}</p>

                    <div className="app-meta">
                      <div className="app-versions">
                        {appItem.installed.installed && appItem.installed.version && (
                          <span className="version-chip">
                            {t.installedVersion(appItem.installed.version)}
                          </span>
                        )}
                        {appItem.release ? (
                          <span className="version-chip highlight">
                            {t.latestVersion(appItem.release.version)}
                          </span>
                        ) : (
                          <span className="version-chip">{t.noRelease}</span>
                        )}
                      </div>
                      <span>{formatBytes(appItem.release?.assetSizeBytes)}</span>
                    </div>

                    {progress && (
                      <div className="progress-box">
                        <div className="progress-label">
                          <span>
                            {progress.stage === "downloading" &&
                              t.stageDownloading(progress.percent)}
                            {progress.stage === "installing" && t.stageInstalling}
                            {progress.stage === "uninstalling" &&
                              t.stageUninstalling}
                            {progress.stage === "done" && t.stageDone}
                          </span>
                          {progress.stage === "downloading" &&
                            progress.downloadedBytes !== null &&
                            progress.totalBytes !== null && (
                              <span>
                                {formatBytes(progress.downloadedBytes)} /{" "}
                                {formatBytes(progress.totalBytes)}
                              </span>
                            )}
                        </div>
                        <div className="progress-track">
                          <div
                            className={`progress-fill ${
                              progress.stage === "installing" ||
                              progress.stage === "uninstalling" ||
                              progress.percent === null
                                ? "indeterminate"
                                : ""
                            }`}
                            style={
                              progress.stage === "downloading" &&
                              progress.percent !== null
                                ? { width: `${progress.percent}%` }
                                : progress.stage === "done"
                                  ? { width: "100%" }
                                  : undefined
                            }
                          />
                        </div>
                      </div>
                    )}

                    {appError && <div className="error-inline">{appError}</div>}

                    <div className="app-actions">
                      <div className="app-actions-left">
                        {appItem.installed.installed ? (
                          <>
                            {appItem.installed.executablePath && (
                              <button
                                className="mini-btn"
                                disabled={busyQueue}
                                onClick={() => handleLaunch(appItem.id)}
                              >
                                <Play size={12} />
                                <span>{t.actionLaunch}</span>
                              </button>
                            )}
                            {appItem.updateAvailable && canInstall && (
                              <button
                                className="mini-btn primary"
                                disabled={busyQueue}
                                onClick={() => handleInstallOne(appItem)}
                              >
                                <ArrowUpCircle size={12} />
                                <span>{t.actionUpdate}</span>
                              </button>
                            )}
                          </>
                        ) : (
                          <button
                            className="mini-btn primary"
                            disabled={!canInstall || busyQueue}
                            onClick={() => handleInstallOne(appItem)}
                          >
                            <Download size={12} />
                            <span>{t.actionInstall}</span>
                          </button>
                        )}
                      </div>

                      <div className="app-actions-right">
                        {appItem.installed.installed &&
                          appItem.installed.uninstallString && (
                            <button
                              className="mini-btn danger"
                              disabled={busyQueue}
                              onClick={() => handleUninstall(appItem)}
                              onMouseLeave={() => {
                                if (confirmUninstallId === appItem.id) {
                                  setConfirmUninstallId(null);
                                }
                              }}
                              title={t.actionUninstall}
                            >
                              <Trash2 size={12} />
                              {confirmUninstallId === appItem.id && (
                                <span>{t.actionUninstallConfirm}</span>
                              )}
                            </button>
                          )}
                        <button
                          className="mini-btn"
                          onClick={() =>
                            handleOpenUrl(
                              appItem.release?.releaseUrl ?? appItem.repoUrl
                            )
                          }
                          title={appItem.repo}
                        >
                          <ExternalLink size={12} />
                        </button>
                      </div>
                    </div>
                  </article>
                );
              })}
            </section>
          </>
        )}
      </main>

      {/* Bottom Action Dock */}
      <footer className="action-dock">
        <div className="dock-info">
          <span className="dock-source">{t.footerSource}</span>
          {selectedIds.length > 0 && (
            <span className="dock-size">
              {t.summaryDownloadSize(formatBytes(totalSelectedBytes))}
            </span>
          )}
        </div>

        <button
          className="primary-cta"
          disabled={busyQueue || selectedIds.length === 0}
          onClick={handleInstallSelected}
        >
          {busyQueue ? (
            <>
              <Loader2 size={16} className="spin" />
              <span>{t.installingQueue}</span>
            </>
          ) : (
            <>
              <Download size={16} />
              <span>
                {selectedIds.length > 0
                  ? t.installSelected(selectedIds.length)
                  : t.installAllDone}
              </span>
            </>
          )}
        </button>
      </footer>
    </div>
  );
}
