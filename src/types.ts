export type Language = "es" | "en";
export type ThemeMode = "dark" | "light";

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
  installerType: "nsis" | "msi" | null;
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
