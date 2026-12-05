# DevPulse — Personalized Desktop Technology News & Opportunity Widget

**DevPulse** is a lightweight, customizable **Windows 11 desktop widget** built with **Tauri 2, React 19, TypeScript (strict), Tailwind CSS v4, Rust, and SQLite**.

Designed for computer engineering students and developers, DevPulse aggregates verified international and Turkish technology news, research papers, hackathons, and developer events directly on your desktop — with zero Electron overhead, no separate backend server, no cloud accounts, and no paid AI APIs.

---

## Key Features

- **29 Computer Engineering Categories:** Artificial Intelligence, Machine Learning, LLMs, Computer Vision, Image Processing, Backend/Frontend/Full Stack, Software Engineering, Programming Languages, Java & Spring Boot, Python, Databases, Cybersecurity, Cloud Computing, DevOps, Operating Systems, Computer Networks, Hardware, Embedded Systems, Robotics, Mobile Development, Open Source, Scientific Research, Software Releases, Tech Industry, Hackathons, Competitions, and Developer Events.
- **Deterministic Personalization (No AI/LLM Required):** First-launch onboarding wizard, interest priorities (`High` / `Medium` / `Low`), followed technologies, custom keywords, per-source Follow/Neutral/Exclude controls, hidden categories, and Turkish/English content filtering.
- **18 Live-Verified News Sources + Custom RSS/Atom:** Hacker News, GitHub Blog, Google Developers, Microsoft Developer, Spring Blog, Hugging Face, InfoQ, arXiv CS, The Hacker News, DEV Community, Rust Blog, Kubernetes Blog, Webrazzi, Technopat, ShiftDelete.Net, Webtekno, DonanımHaber, and Evrim Ağacı — plus custom RSS/Atom feed support with live validation.
- **Hackathon & Competition Tracking (Türkiye & International):** Automated feeds from EventRadar Türkiye (Coderspace, TechCareer.net, Komünite, Tech Istanbul, etc.), GDG & GDG on Campus Türkiye (nationwide `country_code=TR`), Turkish University & City Hackathon RSS, Devpost, GDG Global, and DEV Challenges — with filters for Türkiye, International, Online, In-Person, Student-Friendly, My Interests, and Upcoming Deadlines.
- **Native Windows 11 Widget Behavior:** Frameless, draggable, resizable window with multi-monitor bounds validation and persisted geometry; Compact & Expanded modes; Normal, Always-on-Top, and Desktop-Only stacking modes; System Tray minimize/restore, optional Windows Startup launch, single-instance lock, and clean full exit.
- **Security & Resource Efficiency:** Strict HTML/XSS sanitization (`ammonia`), SSRF host/IP protection, `http`/`https`-only URL enforcement, 5 MiB bounded feed reads, conditional HTTP (`ETag` / `Last-Modified`), adaptive active/idle/sleep-resume background scheduling, and **0.00% idle CPU** usage.

---

## Installation

### Option 1: Prebuilt Windows Installer (Recommended)

1. Download the latest **`DevPulse_1.0.0_x64-setup.exe`** installer from the GitHub **Releases** page.
2. Run the installer and follow the prompts (no Node.js, Rust, or IDE required; uses the built-in Windows 11 Edge WebView2 Runtime).
3. Launch **DevPulse** from the Start Menu and select your interests during first-launch onboarding.

*(If you use the portable build, keep `devpulse.exe` and `WebView2Loader.dll` in the same folder.)*

---

### Option 2: Build from Source

#### Prerequisites
- **Windows 11** (x64)
- **Node.js 20+** and **npm**
- **Rust** (`rustup` — `x86_64-pc-windows-msvc` + Visual Studio C++ Build Tools **or** `x86_64-pc-windows-gnu` + MinGW-w64)
- **Microsoft Edge WebView2 Runtime** (preinstalled on Windows 11)

#### Setup & Development

```powershell
# 1. Clone the repository
git clone https://github.com/<your-username>/<your-repo>.git
cd <your-repo>

# 2. Install frontend dependencies
npm install

# 3. Run in development mode
npm run tauri dev
```

#### Testing & Production Release Build

```powershell
# TypeScript strict check & frontend build
npm run build

# Frontend unit tests (Vitest)
npm test

# Rust unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Production Windows Release build (.exe + NSIS installer)
npm run tauri build
```

> **GNU / MinGW Build Note:** When compiling with `x86_64-pc-windows-gnu`, run `npm run tauri build -- --target x86_64-pc-windows-gnu`. If your workspace path contains non-ASCII characters, set `CARGO_TARGET_DIR` to an ASCII path (e.g., `C:\temp\devpulse-target`).

---

## Project Structure

```text
├── src/                  # React 19 + TypeScript (strict) + Tailwind CSS v4 frontend
│   ├── components/       # TitleBar, NavBar, OnboardingModal, NewsFeed, EventsView, SavedView, SettingsView
│   ├── lib/              # Typed Tauri IPC wrappers and TR/EN i18n dictionary
│   ├── types/            # Strict domain models and 29-category metadata
│   └── __tests__/        # Vitest unit tests
├── src-tauri/            # Tauri 2 + Rust background engine
│   ├── src/              # db, sources, fetcher, events, ranking, dedup, sanitizer, notifier, scheduler, window_manager, win_state
│   └── capabilities/     # Least-privilege Tauri 2 capabilities
└── docs/                 # Source management, measured performance report, and known limitations
```

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl + R` | Refresh news and hackathons now |
| `/` | Focus search input |
| `Escape` | Clear search |
| `1` – `5` | Switch tabs (For You, All News, Hackathons, Saved, Settings) |

## Documentation

- [News & Event Source Management](docs/SOURCES.md)
- [Performance Measurement Report](docs/PERFORMANCE_REPORT.md)
- [Known Limitations](docs/KNOWN_LIMITATIONS.md)
