<p align="center">
  <img src="src-tauri/app-icon.svg" width="84" height="84" alt="Nothing OS 5.0 Suite icon" />
</p>

<h1 align="center">Nothing OS 5.0 Suite — Installer & Hub</h1>

<p align="center">
  <strong>All-in-one Windows installer and desktop hub for Nothing OS 5.0-inspired Tauri apps — built with Tauri v2, React, and Rust.</strong>
</p>

<p align="center">
  <a href="#english">🇬🇧 English</a> ·
  <a href="#español">🇪🇸 Español</a> ·
  <a href="https://github.com/angelvear/nothing-suite-installer/releases">⬇️ Download Release</a>
</p>

<p align="center">
  <img src="docs/screenshots/suite-banner.png" alt="Nothing OS 5.0 Suite Banner" width="100%" />
</p>

---

## English

**Nothing OS 5.0 Suite** brings together all four Nothing OS 5.0-inspired Windows desktop applications in a single, lightweight native installer and management hub. Instead of hunting down individual installers across repositories, you can install, update, launch, and uninstall the entire suite from one frosted-glass window.

### Included Applications

| App | Category | Repository | Description |
| :--- | :--- | :--- | :--- |
| **WidWatch** | Widget | [angelvear/Widwatch](https://github.com/angelvear/Widwatch) | Lightweight desktop clock & Pomodoro widget with Dot Matrix and community themes |
| **DotNotch** | Utility | [angelvear/nothingNotch](https://github.com/angelvear/nothingNotch) | Interactive top-of-screen dynamic notch companion with Nothing OS minimalism |
| **Notes 5.0** | Productivity | [angelvear/Notes5.0](https://github.com/angelvear/Notes5.0) | Frosted-glass Acrylic notepad with color-tagged folders and local atomic storage |
| **Nothing Newsroom** | Widget | [angelvear/Nothing-newsroom](https://github.com/angelvear/Nothing-newsroom) | Desktop widget displaying the latest official Newsroom headlines from nothing.community |

### Features

- **Always Up to Date**: Queries the official GitHub Releases API in real time (with automatic pre-release fallback), so you always get the latest version of every app without rebuilding the installer.
- **Smart Windows Detection**: Scans the Windows Registry (`HKCU` / `HKLM`) and `%LOCALAPPDATA%` to detect which apps are already installed, their installed versions, and whether updates are available.
- **One-Click Batch Install & Update**: Select all apps, pending apps only, or individual picks, see the estimated total download size, and watch real-time download & install progress per app.
- **Silent or Interactive Mode**: Toggle **Silent install** (`/S` for NSIS, `/qn` for MSI) for zero-popup setup, or uncheck it to run each app's standard Windows wizard.
- **Built-in App Hub**: Launch installed apps or cleanly uninstall them directly from the dashboard.
- **Nothing OS 5.0 Frosted Glass UI**: Native Windows Acrylic translucency, **Dark Glass** & **Light Glass** themes, and instant **EN / ES** bilingual switching.

### Screenshots

| Dark Glass | Light Glass |
| :---: | :---: |
| ![Dark Glass](docs/screenshots/dark-glass.png) | ![Light Glass](docs/screenshots/light-glass.png) |

### Download & Installation

1. Go to the [Releases](https://github.com/angelvear/nothing-suite-installer/releases) page.
2. Download `Nothing OS 5.0 Suite_1.0.0_x64-setup.exe` (NSIS installer), `.msi`, or the portable `.exe`.
3. Open **Nothing OS 5.0 Suite**, pick the apps you want, and click **Install / Update**.

### Local Development

Prerequisites: **Node.js 20+** and **Rust** (`cargo` + Windows WebView2 runtime).

```bash
npm install
npm run tauri dev
```

To build the Windows installers (`.exe` NSIS and `.msi`):

```bash
npm run tauri build
```

> **Disclaimer**: Unofficial community fan project inspired by Nothing OS. Not affiliated with or endorsed by Nothing Technology Limited.

---

## Español

**Nothing OS 5.0 Suite** reúne las cuatro aplicaciones de escritorio para Windows inspiradas en **Nothing OS 5.0** en un único instalador ligero y centro de gestión nativo. En lugar de descargar cada instalador por separado, puedes instalar, actualizar, abrir y desinstalar toda la suite desde una sola ventana de cristal esmerilado.

### Aplicaciones incluidas

| App | Categoría | Repositorio | Descripción |
| :--- | :--- | :--- | :--- |
| **WidWatch** | Widget | [angelvear/Widwatch](https://github.com/angelvear/Widwatch) | Reloj de escritorio ligero y temporizador Pomodoro con estética Dot Matrix y temas |
| **DotNotch** | Utilidad | [angelvear/nothingNotch](https://github.com/angelvear/nothingNotch) | Isla dinámica / notch interactivo en el borde superior para Windows |
| **Notes 5.0** | Productividad | [angelvear/Notes5.0](https://github.com/angelvear/Notes5.0) | Bloc de notas con cristal Acrylic nativo, carpetas con etiquetas de color y guardado local |
| **Nothing Newsroom** | Widget | [angelvear/Nothing-newsroom](https://github.com/angelvear/Nothing-newsroom) | Widget de escritorio con los últimos titulares oficiales de Newsroom en nothing.community |

### Características

- **Siempre a la última**: consulta en tiempo real las releases oficiales de GitHub de cada proyecto (con soporte automático para pre-releases), descargando siempre la última versión disponible.
- **Detección inteligente en Windows**: lee el Registro de Windows (`HKCU` / `HKLM`) y `%LOCALAPPDATA%` para detectar qué apps ya tienes instaladas, su versión actual y si hay actualizaciones disponibles.
- **Instalación y actualización en lote**: selecciona todas las apps, solo las pendientes o las que prefieras, consulta el tamaño estimado de descarga y sigue el progreso en vivo.
- **Modo silencioso o interactivo**: activa **Instalación silenciosa** (`/S` en NSIS, `/qn` en MSI) para instalar sin ventanas emergentes, o desactívalo si prefieres ver cada asistente paso a paso.
- **Hub de aplicaciones**: abre las apps instaladas o desinstálalas limpiamente desde el mismo panel.
- **Estética Nothing OS 5.0**: transparencia Acrylic nativa de Windows, cambio instantáneo entre **Dark Glass** y **Light Glass**, e interfaz bilingüe **ES / EN**.

### Capturas

| Dark Glass | Light Glass |
| :---: | :---: |
| ![Dark Glass](docs/screenshots/dark-glass.png) | ![Light Glass](docs/screenshots/light-glass.png) |

### Descarga e instalación

1. Entra en la sección de [Releases](https://github.com/angelvear/nothing-suite-installer/releases).
2. Descarga `Nothing OS 5.0 Suite_1.0.0_x64-setup.exe` (o el `.msi`).
3. Abre **Nothing OS 5.0 Suite**, marca las apps que quieras y pulsa **Instalar / actualizar**.

### Desarrollo local

Requisitos: **Node.js 20+** y **Rust** (`cargo` + WebView2 en Windows).

```bash
npm install
npm run tauri dev
```

Para compilar los instaladores de Windows (`.exe` NSIS y `.msi`):

```bash
npm run tauri build
```

> **Aviso**: Proyecto comunitario no oficial inspirado en Nothing OS. No está afiliado ni respaldado por Nothing Technology Limited.
