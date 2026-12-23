export type Language = "es" | "en";
export type ThemeMode = "dark" | "light";

export interface PlatformInfo {
  os: string;
  arch: string;
  isLinuxHub: boolean;
  desktopEnv: string | null;
  sessionType: string | null;
  supportsSilentInstall: boolean;
  packageBackend: string;
}

export interface InstalledInfo {
  installed: boolean;
  version: string | null;
  installLocation: string | null;
  executablePath: string | null;
  uninstallString: string | null;
}

export interface ReleaseInfo {
  tagName: string;
  version: string;
  releaseName: string;
  releaseUrl: string;
  publishedAt: string | null;
  assetName: string | null;
  downloadUrl: string | null;
  assetSizeBytes: number | null;
  installerType: "nsis" | "msi" | "flatpak" | "os-suite" | "rpm" | null;
}

export interface AppStatus {
  id: string;
  name: string;
  repo: string;
  repoUrl: string;
  category: string;
  installed: InstalledInfo;
  release: ReleaseInfo | null;
  updateAvailable: boolean;
  fetchError: string | null;
}

export interface ProgressEvent {
  appId: string;
  stage: "downloading" | "installing" | "uninstalling" | "done" | "error";
  percent: number | null;
  downloadedBytes: number | null;
  totalBytes: number | null;
  message: string | null;
}

export interface PlasmoidStatus {
  id: string;
  pluginId: string;
  name: string;
  description: string;
  installed: boolean;
  enabled: boolean;
  containmentId: string | null;
  appletId: string | null;
  message: string | null;
}

export interface BootcStatus {
  available: boolean;
  bootedImage: string | null;
  bootedTag: string | null;
  bootedDigest: string | null;
  bootedVersion: string | null;
  stagedUpdate: boolean;
  stagedImage: string | null;
  stagedDigest: string | null;
  rollbackAvailable: boolean;
  rollbackImage: string | null;
  error: string | null;
}

export interface OrcaStatus {
  available: boolean;
  binaryPath: string | null;
  serviceState: string;
  serviceActive: boolean;
  error: string | null;
}
