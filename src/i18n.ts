import { Language } from "./types";

export interface AppMetaCopy {
  tagline: string;
  description: string;
  badge: string;
}

export interface Translations {
  brandTitle: string;
  brandSubtitle: string;
  heroEyebrow: string;
  heroTitle: string;
  heroDesc: string;
  refresh: string;
  refreshing: string;
  selectAll: string;
  selectPending: string;
  clearSelection: string;
  silentMode: string;
  silentModeHint: string;
  installSelected: (count: number) => string;
  installAllDone: string;
  installingQueue: string;
  statusInstalled: string;
  statusUpdate: string;
  statusNotInstalled: string;
  statusError: string;
  installedVersion: (v: string) => string;
  latestVersion: (v: string) => string;
  noRelease: string;
  actionInstall: string;
  actionUpdate: string;
  actionLaunch: string;
  actionUninstall: string;
  actionUninstallConfirm: string;
  stageDownloading: (pct: number | null) => string;
  stageInstalling: string;
  stageUninstalling: string;
  stageDone: string;
  summaryInstalled: (n: number, total: number) => string;
  summaryUpdates: (n: number) => string;
  summaryDownloadSize: (size: string) => string;
  footerSource: string;
  loadingSuite: string;
  apps: Record<string, AppMetaCopy>;
}

const ES: Translations = {
  brandTitle: "NOTHING OS (5.0)",
  brandSubtitle: "SUITE INSTALLER",
  heroEyebrow: "WINDOWS DESKTOP SUITE · TAURI V2",
  heroTitle: "Todas tus apps Nothing OS 5.0 en un solo sitio.",
  heroDesc:
    "Descarga siempre la última release oficial de GitHub, detecta las aplicaciones ya instaladas en tu PC y gestiona instalaciones, actualizaciones y lanzamientos con un clic.",
  refresh: "Actualizar",
  refreshing: "Comprobando...",
  selectAll: "Seleccionar todo",
  selectPending: "Solo pendientes",
  clearSelection: "Limpiar",
  silentMode: "Instalación silenciosa",
  silentModeHint: "Instala sin ventanas emergentes (/S)",
  installSelected: (n) =>
    n === 1 ? "Instalar / actualizar (1 app)" : `Instalar / actualizar (${n} apps)`,
  installAllDone: "Selecciona apps para instalar",
  installingQueue: "Instalando suite...",
  statusInstalled: "Instalada",
  statusUpdate: "Actualización",
  statusNotInstalled: "Disponible",
  statusError: "Error de red",
  installedVersion: (v) => `Instalada v${v}`,
  latestVersion: (v) => `Última v${v}`,
  noRelease: "Sin release",
  actionInstall: "Instalar",
  actionUpdate: "Actualizar",
  actionLaunch: "Abrir",
  actionUninstall: "Desinstalar",
  actionUninstallConfirm: "¿Confirmar?",
  stageDownloading: (pct) =>
    pct !== null ? `Descargando ${pct}%` : "Descargando...",
  stageInstalling: "Instalando en Windows...",
  stageUninstalling: "Desinstalando...",
  stageDone: "Completado",
  summaryInstalled: (n, total) => `${n} / ${total} instaladas`,
  summaryUpdates: (n) =>
    n === 1 ? "1 actualización disponible" : `${n} actualizaciones disponibles`,
  summaryDownloadSize: (s) => `Descarga estimada: ${s}`,
  footerSource: "Releases oficiales en vivo desde GitHub · angelvear",
  loadingSuite: "Consultando releases de GitHub y apps instaladas...",
  apps: {
    widwatch: {
      tagline: "Reloj de escritorio & Pomodoro",
      description:
        "Widget ligero de reloj y temporizador Pomodoro con estética Dot Matrix y temas de la comunidad.",
      badge: "WIDGET",
    },
    dotnotch: {
      tagline: "Isla dinámica para Windows",
      description:
        "Notch interactivo en el borde superior de la pantalla con estilo minimalista Nothing OS.",
      badge: "UTILIDAD",
    },
    notes50: {
      tagline: "Bloc de notas en cristal esmerilado",
      description:
        "Notas rápidas con transparencia Acrylic nativa, carpetas con etiquetas de color y guardado local.",
      badge: "PRODUCTIVIDAD",
    },
    newsroom: {
      tagline: "Titulares de Nothing Community",
      description:
        "Widget de escritorio con las últimas publicaciones oficiales de Newsroom de nothing.community.",
      badge: "WIDGET",
    },
  },
};

const EN: Translations = {
  brandTitle: "NOTHING OS (5.0)",
  brandSubtitle: "SUITE INSTALLER",
  heroEyebrow: "WINDOWS DESKTOP SUITE · TAURI V2",
  heroTitle: "All your Nothing OS 5.0 apps in one place.",
  heroDesc:
    "Always pulls the latest official GitHub releases, detects apps already installed on Windows, and handles one-click installs, updates, and launches.",
  refresh: "Refresh",
  refreshing: "Checking...",
  selectAll: "Select all",
  selectPending: "Pending only",
  clearSelection: "Clear",
  silentMode: "Silent install",
  silentModeHint: "Install with zero setup popups (/S)",
  installSelected: (n) =>
    n === 1 ? "Install / Update (1 app)" : `Install / Update (${n} apps)`,
  installAllDone: "Select apps to install",
  installingQueue: "Installing suite...",
  statusInstalled: "Installed",
  statusUpdate: "Update",
  statusNotInstalled: "Available",
  statusError: "Network error",
  installedVersion: (v) => `Installed v${v}`,
  latestVersion: (v) => `Latest v${v}`,
  noRelease: "No release",
  actionInstall: "Install",
  actionUpdate: "Update",
  actionLaunch: "Open",
  actionUninstall: "Uninstall",
  actionUninstallConfirm: "Confirm?",
  stageDownloading: (pct) =>
    pct !== null ? `Downloading ${pct}%` : "Downloading...",
  stageInstalling: "Installing on Windows...",
  stageUninstalling: "Uninstalling...",
  stageDone: "Completed",
  summaryInstalled: (n, total) => `${n} / ${total} installed`,
  summaryUpdates: (n) =>
    n === 1 ? "1 update available" : `${n} updates available`,
  summaryDownloadSize: (s) => `Estimated download: ${s}`,
  footerSource: "Live official releases from GitHub · angelvear",
  loadingSuite: "Checking GitHub releases & installed Windows apps...",
  apps: {
    widwatch: {
      tagline: "Desktop Clock & Pomodoro",
      description:
        "Lightweight desktop clock and Pomodoro widget featuring Dot Matrix and community themes.",
      badge: "WIDGET",
    },
    dotnotch: {
      tagline: "Dynamic Notch for Windows",
      description:
        "Interactive top-of-screen dynamic island companion crafted with Nothing OS minimalism.",
      badge: "UTILITY",
    },
    notes50: {
      tagline: "Frosted Glass Notepad",
      description:
        "Fast native Windows Acrylic notepad with color-tagged folders and local atomic storage.",
      badge: "PRODUCTIVITY",
    },
    newsroom: {
      tagline: "Nothing Community Headlines",
      description:
        "Desktop widget displaying the latest official Newsroom posts from nothing.community.",
      badge: "WIDGET",
    },
  },
};

export function getCopy(lang: Language): Translations {
  return lang === "es" ? ES : EN;
}

export function formatBytes(bytes: number | null | undefined): string {
  if (!bytes || bytes <= 0) return "—";
  const mb = bytes / (1024 * 1024);
  if (mb >= 1) return `${mb.toFixed(1)} MB`;
  const kb = bytes / 1024;
  return `${kb.toFixed(0)} KB`;
}
