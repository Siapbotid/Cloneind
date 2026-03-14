# PRD - Cloneind Anti-Detect Browser

## Product Requirements Document (PRD)

| Field            | Value                                      |
|:-----------------|:-------------------------------------------|
| **Product Name** | Cloneind                                   |
| **Version**      | 2.0                                        |
| **Status**       | Approved for Development                   |
| **Last Updated** | 2026-03-14                                 |
| **Author**       | Cloneind Product Team                      |
| **Target**       | Windows 10+ & macOS 11+                    |
| **Tech Stack**   | Tauri (Rust) + React + TypeScript          |

---

## Table of Contents

1. [Executive Summary](#1-executive-summary)
2. [User Personas](#2-user-personas)
3. [Fitur & Requirements](#3-fitur--requirements)
4. [UI/UX Wireframe](#4-uiux-wireframe)
5. [Technical Architecture](#5-technical-architecture)
6. [Chromium Engine Management](#6-chromium-engine-management)
7. [Cloud Sync Architecture](#7-cloud-sync-architecture)
8. [Error Handling & Recovery](#8-error-handling--recovery)
9. [Offline Mode Behavior](#9-offline-mode-behavior)
10. [Logging & Monitoring](#10-logging--monitoring)
11. [Pricing & Business Model](#11-pricing--business-model)
12. [Development Roadmap](#12-development-roadmap)
13. [Performance Targets](#13-performance-targets)
14. [Security Requirements](#14-security-requirements)
15. [Testing Strategy](#15-testing-strategy)
16. [CI/CD & DevOps Pipeline](#16-cicd--devops-pipeline)
17. [Legal & Compliance](#17-legal--compliance)
18. [Success Metrics (KPIs)](#18-success-metrics-kpis)

---

# 1. EXECUTIVE SUMMARY

## 1.1 Nama Produk

**Cloneind** - Multi-Profile Anti-Detect Browser

## 1.2 Tagline

*"One Machine. Unlimited Identities."*

## 1.3 Deskripsi Singkat

Cloneind adalah aplikasi desktop multi-platform (Windows & macOS) yang memungkinkan pengguna menjalankan **ratusan profil browser** secara bersamaan, masing-masing dengan **fingerprint digital unik** yang tidak saling terhubung. Aplikasi ini dirancang untuk kebutuhan digital marketing, e-commerce multi-akun, social media management, affiliate marketing, dan web scraping.

## 1.4 Target Platform

| Platform | Minimum OS Version         | Architecture                          |
|:---------|:---------------------------|:--------------------------------------|
| Windows  | Windows 10 (build 1803+)   | x64, ARM64                            |
| macOS    | macOS 11 Big Sur+          | x64 (Intel), ARM64 (Apple Silicon)    |

## 1.5 Tech Stack

```
+-----------------------------------------------------+
|                   CLONEIND STACK                    |
+-----------------------------------------------------+
|                                                     |
|  +---------------------------------------------+   |
|  |            FRONTEND (UI Layer)              |   |
|  |  - TypeScript                               |   |
|  |  - React 18+                                |   |
|  |  - TailwindCSS                              |   |
|  |  - Zustand (State Management)               |   |
|  |  - React Router v6                          |   |
|  |  - Shadcn/UI (Component Library)            |   |
|  |  - react-i18next (Internationalization)     |   |
|  +---------------------------------------------+   |
|                       |                             |
|                  Tauri IPC Bridge                    |
|                       |                             |
|  +---------------------------------------------+   |
|  |            BACKEND (Core Layer)             |   |
|  |  - Rust (Tauri Backend)                     |   |
|  |  - SQLite (Local Database)                  |   |
|  |  - Chromium Launcher (std::process)         |   |
|  |  - AES-256-GCM Encryption                   |   |
|  |  - reqwest (HTTP Client for API)            |   |
|  |  - sysinfo (System Resource Monitor)        |   |
|  +---------------------------------------------+   |
|                                                     |
|  +---------------------------------------------+   |
|  |          BROWSER ENGINE (Runtime)           |   |
|  |  - Chromium 120+ (Downloaded separately)    |   |
|  |  - Custom Chrome Extension (Manifest V3)    |   |
|  |  - Chrome DevTools Protocol (CDP)           |   |
|  +---------------------------------------------+   |
|                                                     |
|  +---------------------------------------------+   |
|  |          CLOUD SERVICES (Optional)          |   |
|  |  - Supabase (Auth + Realtime DB + Storage)  |   |
|  |  - Cloudflare R2 (Profile Backup)           |   |
|  |  - REST API (License & Team Management)     |   |
|  |  - Sentry (Crash Reporting, opt-in)         |   |
|  +---------------------------------------------+   |
|                                                     |
+-----------------------------------------------------+
```

## 1.6 Kompetitor Langsung

| Kompetitor   | Harga        | Kelebihan               | Kelemahan             |
|:-------------|:-------------|:------------------------|:----------------------|
| GoLogin      | $49-199/mo   | UI bagus, cloud         | Mahal, lambat         |
| AdsPower     | $9-50/mo     | Murah, fitur lengkap    | UI kurang modern      |
| MostLogin    | Free-$9/mo   | Ringan                  | Fitur terbatas        |
| IXBrowser    | Free-$5/mo   | Stabil                  | Hanya Windows         |
| Dolphin Anty | $89-299/mo   | Fingerprint kuat        | Sangat mahal          |

## 1.7 Keunggulan Cloneind

- Lebih ringan dari semua kompetitor (Tauri, bukan Electron)
- Installer kecil (<20 MB vs 300-500 MB kompetitor)
- RAM hemat (50-80% lebih hemat dari Electron-based)
- Support macOS Apple Silicon native
- Free tier yang generous (10 profil gratis)
- UI modern & clean
- Open-source friendly (bisa self-host)

---

# 2. USER PERSONAS

## Persona 1: Digital Marketer (Primary)
- Nama: Andi (28 tahun)
- Pekerjaan: Facebook Ads Manager
- Kebutuhan: Menjalankan 50-100 akun FB Ads sekaligus
- Pain Point: Akun sering kena banned karena fingerprint sama
- Budget: $20-50/bulan
- Device: MacBook Pro M2, 16GB RAM

## Persona 2: E-Commerce Seller (Primary)
- Nama: Sari (32 tahun)
- Pekerjaan: Shopee/Tokopedia Multi-Store Owner
- Kebutuhan: Manage 20-30 toko online dari 1 laptop
- Pain Point: Harus pakai banyak HP/laptop untuk beda akun
- Budget: $10-30/bulan
- Device: Windows Laptop, 8GB RAM

## Persona 3: Social Media Agency (Secondary)
- Nama: Budi (35 tahun)
- Pekerjaan: Agency Owner, manage 200+ akun IG/TikTok klien
- Kebutuhan: Team collaboration, share profil ke 5 karyawan
- Pain Point: Tidak ada tool yang support team dengan harga terjangkau
- Budget: $50-100/bulan
- Device: Mix Windows & macOS

## Persona 4: Web Scraper / Data Analyst (Secondary)
- Nama: Dewi (26 tahun)
- Pekerjaan: Data Analyst / Researcher
- Kebutuhan: Scraping data tanpa terblokir, rotate fingerprint
- Pain Point: IP diblokir, captcha terus-menerus
- Budget: $20-40/bulan
- Device: Windows Desktop, 32GB RAM

---

# 3. FITUR & REQUIREMENTS

## 3.1 Arsitektur Aplikasi

```
+--------------------------------------------------------------+
|                        CLONEIND APP                          |
|                                                              |
|  +--------------------------------------------------------+  |
|  |                    MAIN WINDOW (Tauri)                  |  |
|  |                                                        |  |
|  |  +----------+  +----------------------------------+   |  |
|  |  |          |  |                                  |   |  |
|  |  | SIDEBAR  |  |         MAIN CONTENT             |   |  |
|  |  |          |  |                                  |   |  |
|  |  | - Dash   |  |  +--------------------------+   |   |  |
|  |  | - Profile|  |  |   Profile Cards Grid     |   |   |  |
|  |  | - Proxy  |  |  |                          |   |   |  |
|  |  | - Group  |  |  |  +----+ +----+ +----+   |   |   |  |
|  |  | - Trash  |  |  |  | P1 | | P2 | | P3 |   |   |   |  |
|  |  | - Exten  |  |  |  +----+ +----+ +----+   |   |   |  |
|  |  | - Autom  |  |  |                          |   |   |  |
|  |  | - Team   |  |  +--------------------------+   |   |  |
|  |  | - Setting|  |                                  |   |  |
|  |  +----------+  +----------------------------------+   |  |
|  +--------------------------------------------------------+  |
|                                                              |
|  +--------------------------------------------------------+  |
|  |              BACKGROUND SERVICES (Rust)                |  |
|  |  - Profile Manager    - Proxy Checker                  |  |
|  |  - Browser Launcher   - Fingerprint Generator          |  |
|  |  - Database Manager   - Encryption Service             |  |
|  |  - Cloud Sync         - License Validator              |  |
|  |  - Process Monitor    - Chromium Manager               |  |
|  +--------------------------------------------------------+  |
+--------------------------------------------------------------+
```

## 3.2 Module Breakdown

### MODULE 1: Authentication & License (Priority: P0)

| ID      | Fitur                | Deskripsi                                         | Priority |
|:--------|:---------------------|:--------------------------------------------------|:---------|
| AUTH-01 | Email/Password Login | Login menggunakan email & password                | P0       |
| AUTH-02 | Google OAuth Login   | Login dengan Google account                       | P1       |
| AUTH-03 | Registration         | Registrasi akun baru dengan email verification    | P0       |
| AUTH-04 | Forgot Password      | Reset password via email                          | P0       |
| AUTH-05 | License Validation   | Cek license plan (Free/Pro/Enterprise)            | P0       |
| AUTH-06 | Session Management   | Auto logout setelah 30 hari inaktif               | P1       |
| AUTH-07 | Device Binding       | Batasi 1 akun max 3 device                        | P1       |
| AUTH-08 | 2FA (TOTP)           | Two-factor authentication                         | P2       |

**Data Model - Backend Only (Rust struct / Supabase)**

```typescript
// Backend-only model (TIDAK dikirim ke frontend)
interface UserBackend {
  id: string;               // UUID
  email: string;
  password_hash: string;    // bcrypt (server-side only)
  name: string;
  avatar_url?: string;
  plan: 'free' | 'starter' | 'pro' | 'enterprise';
  plan_expires_at?: number; // Unix timestamp
  max_profiles: number;
  max_team_members: number;
  created_at: number;
  updated_at: number;
}

// Frontend-safe model (dikirim ke client via IPC)
interface User {
  id: string;
  email: string;
  name: string;
  avatar_url?: string;
  plan: 'free' | 'starter' | 'pro' | 'enterprise';
  plan_expires_at?: number;
  max_profiles: number;
  max_team_members: number;
  devices: DeviceInfo[];
}

interface DeviceInfo {
  id: string;
  device_name: string;
  os: 'windows' | 'macos';
  os_version: string;
  last_active: number;      // Unix timestamp
  ip_address: string;
  is_current: boolean;
}
```

### MODULE 2: Browser Profile Management (Priority: P0)

| ID       | Fitur             | Deskripsi                                           | Priority |
|:---------|:------------------|:----------------------------------------------------|:---------|
| PROF-01  | Create Profile    | Buat profil browser baru dengan fingerprint unik    | P0       |
| PROF-02  | Quick Create      | Profil cepat 1 klik (auto-generate semua)          | P0       |
| PROF-03  | Batch Create      | Buat 10-100 profil sekaligus                       | P0       |
| PROF-04  | Edit Profile      | Edit konfigurasi profil (proxy, fingerprint, dll.)  | P0       |
| PROF-05  | Delete Profile    | Hapus profil (soft delete, masuk trash)             | P0       |
| PROF-06  | Clone Profile     | Duplikasi profil dengan fingerprint baru            | P0       |
| PROF-07  | Launch Browser    | Buka browser Chromium dengan profil terpilih        | P0       |
| PROF-08  | Close Browser     | Tutup browser & simpan session/cookies              | P0       |
| PROF-09  | Profile Status    | Status (idle/running/error)                         | P0       |
| PROF-10  | Profile Search    | Cari profil berdasarkan nama/tag/group              | P0       |
| PROF-11  | Profile Sort      | Sort by nama, tanggal, status, last used            | P0       |
| PROF-12  | Profile Tags      | Tambahkan tag/label ke profil                       | P0       |
| PROF-13  | Profile Groups    | Kelompokkan profil dalam folder/group               | P0       |
| PROF-14  | Profile Notes     | Tambahkan catatan ke setiap profil                  | P1       |
| PROF-15  | Profile Export    | Export profil ke file (.cloneind format)            | P1       |
| PROF-16  | Profile Import    | Import profil dari file atau kompetitor             | P1       |
| PROF-17  | Batch Launch      | Buka banyak browser sekaligus (max 20)              | P1       |
| PROF-18  | Batch Close       | Tutup semua browser yang sedang berjalan            | P1       |
| PROF-19  | Profile Lock      | Kunci profil agar tidak bisa diedit/dihapus         | P2       |
| PROF-20  | Trash & Restore   | Profil dihapus masuk trash, bisa di-restore 30 hari | P1       |

**Profile Import/Export Format**

```
.cloneind format = ZIP archive containing:
  manifest.json          -- Version, export date, profile count
  profiles/
    {profile-id}/
      profile.json       -- Profile metadata + fingerprint config
      cookies.json       -- Cookies in JSON format
      notes.txt          -- Profile notes (optional)
  proxies.json           -- Associated proxy configurations
  groups.json            -- Group/tag information

Supported import from competitors:
  GoLogin    -> .gologin export format (JSON)
  AdsPower   -> .adspower export format (JSON)
  Generic    -> JSON with mapped fields
```

**Data Model (TypeScript)**

```typescript
interface BrowserProfile {
  id: string;                    // UUID v4
  user_id: string;               // Owner
  name: string;                  // "FB Ads Account 01"
  group_id?: string;             // Group/Folder
  tag_ids: string[];             // Reference to tags table (join)
  notes?: string;                // Free text notes

  status: 'idle' | 'running' | 'error';
  pid?: number;                  // Process ID when running
  debug_port?: number;           // CDP remote debugging port
  last_opened_at?: number;       // Unix timestamp

  browser_type: 'chromium';      // Future: 'firefox'
  startup_urls: string[];        // URLs to open on launch

  fingerprint: BrowserFingerprint;
  proxy_id?: string;             // Reference to proxies table
  cookies?: CookieEntry[];
  extension_ids: string[];       // Extension IDs

  user_data_dir: string;         // Local path to Chrome profile
  profile_size_mb: number;       // Disk usage

  is_locked: boolean;
  is_deleted: boolean;           // Soft delete
  deleted_at?: number;
  created_at: number;
  updated_at: number;
}
```

### MODULE 3: Fingerprint Engine (Priority: P0)

| ID   | Parameter            | Deskripsi                                 | Spoofing Method                        | Priority |
|:-----|:---------------------|:------------------------------------------|:---------------------------------------|:---------|
| FP-01| User Agent           | Browser name, version, OS info            | Chrome launch flag + JS override       | P0       |
| FP-02| Screen Resolution    | Width, height, availWidth, availHeight    | JS override via extension              | P0       |
| FP-03| Timezone             | Timezone string & offset                  | Chrome flag --timezone                 | P0       |
| FP-04| Language             | navigator.language, Accept-Language       | Chrome flag --lang                     | P0       |
| FP-05| Geolocation          | GPS coordinates (lat, lng)                | Extension override                     | P0       |
| FP-06| WebRTC               | Local IP, public IP leak prevention       | Extension + Chrome policy              | P0       |
| FP-07| Canvas               | Canvas 2D fingerprint                     | Noise injection via extension          | P0       |
| FP-08| WebGL                | WebGL fingerprint, vendor, renderer       | Noise injection + Chrome flag          | P0       |
| FP-09| AudioContext         | Audio processing fingerprint              | Noise injection via extension          | P0       |
| FP-10| Fonts                | Installed font list                       | Extension override                     | P0       |
| FP-11| Hardware Concurrency | navigator.hardwareConcurrency             | JS override                            | P1       |
| FP-12| Device Memory        | navigator.deviceMemory                    | JS override                            | P1       |
| FP-13| Platform             | navigator.platform                        | JS override                            | P0       |
| FP-14| Color Depth          | screen.colorDepth                         | JS override                            | P1       |
| FP-15| Pixel Ratio          | window.devicePixelRatio                   | JS override                            | P1       |
| FP-16| Touch Support        | navigator.maxTouchPoints                  | JS override                            | P1       |
| FP-17| Do Not Track         | navigator.doNotTrack                      | Chrome flag                            | P2       |
| FP-18| Battery API          | navigator.getBattery()                    | Extension block/override               | P2       |
| FP-19| Clipboard API        | Clipboard read/write behavior             | Extension override                     | P2       |
| FP-20| GPU Vendor/Renderer  | WEBGL_debug_renderer_info                 | JS override + noise                    | P0       |
| FP-21| ClientRects          | Element.getClientRects() fingerprint      | Noise injection                        | P1       |
| FP-22| Speech Voices        | speechSynthesis.getVoices()               | Extension override                     | P2       |
| FP-23| Media Devices        | navigator.mediaDevices.enumerateDevices() | Extension override                     | P1       |
| FP-24| Connection Type      | navigator.connection                      | Extension override                     | P2       |
| FP-25| Plugins              | navigator.plugins list                    | JS override                            | P1       |

**Data Model (TypeScript)**

```typescript
interface BrowserFingerprint {
  user_agent: string;
  platform: 'Win32' | 'MacIntel' | 'Linux x86_64';
  language: string;
  languages: string[];
  hardware_concurrency: number;
  device_memory: number;
  do_not_track: '0' | '1' | null;
  screen_width: number;
  screen_height: number;
  screen_avail_width: number;
  screen_avail_height: number;
  color_depth: 24 | 32;
  pixel_ratio: number;
  max_touch_points: number;
  canvas_noise_seed: number;
  webgl_noise_seed: number;
  webgl_vendor: string;
  webgl_renderer: string;
  audio_noise_seed: number;
  timezone: string;
  timezone_offset: number;
  geolocation: {
    latitude: number;
    longitude: number;
    accuracy: number;
  };
  webrtc_mode: 'real' | 'disabled' | 'custom';
  webrtc_public_ip?: string;
  webrtc_local_ip?: string;
  fonts: string[];
  plugins: PluginInfo[];
  media_devices: MediaDeviceInfo[];
  client_rects_noise_seed: number;
}

interface FingerprintPreset {
  os: 'windows_10' | 'windows_11' | 'macos_13' | 'macos_14';
  browser_version: string;
  device_type: 'desktop' | 'laptop';
  gpu_tier: 'low' | 'mid' | 'high';
  country: string;
}
```

### Referenced Interface Definitions

```typescript
interface PluginInfo {
  name: string;
  description: string;
  filename: string;
  version: string;
}

interface MediaDeviceInfo {
  deviceId: string;
  kind: 'audioinput' | 'audiooutput' | 'videoinput';
  label: string;
  groupId: string;
}

interface NotificationPayload {
  id: string;
  type: 'success' | 'error' | 'warning' | 'info';
  title: string;
  message: string;
  duration?: number;       // Auto-dismiss ms (default: 5000)
  action?: { label: string; callback: string; };
}
```

### MODULE 4: Proxy Management (Priority: P0)

| ID        | Fitur              | Deskripsi                                      | Priority |
|:----------|:-------------------|:------------------------------------------------|:---------|
| PROXY-01  | Add Proxy          | Tambah proxy manual (host:port:user:pass)      | P0       |
| PROXY-02  | Proxy Types        | Support HTTP, HTTPS, SOCKS4, SOCKS5            | P0       |
| PROXY-03  | Proxy Auth         | Username/password authentication               | P0       |
| PROXY-04  | Proxy Checker      | Test proxy speed & connectivity                | P0       |
| PROXY-05  | Batch Import       | Import proxy dari text/CSV (100+ sekaligus)    | P0       |
| PROXY-06  | Batch Export       | Export proxy list ke text/CSV                  | P1       |
| PROXY-07  | Proxy Status       | Real-time status (alive/dead/slow)             | P0       |
| PROXY-08  | Auto-Assign        | Auto-assign proxy ke profil baru               | P1       |
| PROXY-09  | IP Geolocation     | Auto-detect negara/kota dari IP proxy          | P1       |
| PROXY-10  | Proxy Groups       | Kelompokkan proxy (by country, provider)       | P2       |
| PROXY-11  | Proxy Rotation     | Rotate proxy otomatis per session              | P2       |
| PROXY-12  | Speed Test         | Ukur latency & bandwidth proxy                 | P1       |
| PROXY-13  | Proxy Provider API | Integrasi dengan 922, Bright Data, dll.        | P2       |

**Data Model (TypeScript)**

```typescript
interface ProxyConfig {
  id: string;
  name?: string;
  type: 'http' | 'https' | 'socks4' | 'socks5';
  host: string;
  port: number;
  username?: string;
  password?: string;         // Encrypted at rest (AES-256-GCM)
  country?: string;
  city?: string;
  isp?: string;
  ip_address?: string;
  status: 'unchecked' | 'alive' | 'dead' | 'slow';
  latency_ms?: number;
  last_checked_at?: number;
  group_id?: string;
  tag_ids: string[];
  created_at: number;
  updated_at: number;
}
```

### MODULE 5: Cookie Management (Priority: P0)

| ID       | Fitur            | Deskripsi                                     | Priority |
|:---------|:-----------------|:----------------------------------------------|:---------|
| COOK-01  | Import Cookies   | Import cookies dari JSON/Netscape format      | P0       |
| COOK-02  | Export Cookies   | Export cookies dari profil aktif              | P0       |
| COOK-03  | Cookie Editor    | View & edit cookies individual                | P1       |
| COOK-04  | Batch Import     | Import cookies ke banyak profil sekaligus     | P1       |
| COOK-05  | Cookie Viewer    | Tampilkan semua cookies per domain            | P1       |
| COOK-06  | Clear Cookies    | Hapus semua cookies di satu profil            | P0       |
| COOK-07  | Cookie Format    | Support JSON, Netscape, EditThisCookie format | P0       |

**Data Model (TypeScript)**

```typescript
interface CookieEntry {
  domain: string;
  name: string;
  value: string;
  path: string;
  expires: number;          // Unix timestamp
  httpOnly: boolean;
  secure: boolean;
  sameSite: 'Strict' | 'Lax' | 'None';
}

type CookieFormat = 'json' | 'netscape' | 'editthiscookie' | 'base64';
```

### MODULE 6: Extension Management (Priority: P1)

| ID      | Fitur                 | Deskripsi                               | Priority |
|:--------|:----------------------|:----------------------------------------|:---------|
| EXT-01  | Install Extension     | Install extension dari .crx file        | P1       |
| EXT-02  | Extension Library     | Library extension yang sering dipakai   | P1       |
| EXT-03  | Global Extensions     | Extension otomatis di semua profil      | P1       |
| EXT-04  | Per-Profile Extensions| Extension khusus per profil             | P1       |
| EXT-05  | Extension Sync        | Sync extension settings antar profil    | P2       |
| EXT-06  | Disable/Enable        | Toggle extension per profil             | P1       |

### MODULE 7: Team Collaboration (Priority: P1)

| ID       | Fitur              | Deskripsi                                      | Priority |
|:---------|:-------------------|:------------------------------------------------|:---------|
| TEAM-01  | Create Team        | Buat team workspace                             | P1       |
| TEAM-02  | Invite Member      | Invite via email                                | P1       |
| TEAM-03  | Role Management    | Assign role (Owner/Admin/Member/Viewer)         | P1       |
| TEAM-04  | Profile Sharing    | Share profil ke team member tertentu            | P1       |
| TEAM-05  | Profile Transfer   | Transfer ownership profil ke member lain        | P1       |
| TEAM-06  | Activity Log       | Log siapa yang buka/edit profil kapan           | P1       |
| TEAM-07  | Concurrent Lock    | Cegah 2 orang buka profil yang sama             | P1       |
| TEAM-08  | Team Proxy Pool    | Shared proxy pool untuk semua member            | P2       |

**Data Model (TypeScript)**

```typescript
interface Team {
  id: string;
  name: string;
  owner_id: string;
  members: TeamMember[];
  max_members: number;
  created_at: number;
}

interface TeamMember {
  user_id: string;
  role: 'owner' | 'admin' | 'member' | 'viewer';
  profile_access: string[];     // Profile IDs they can access
  invited_at: number;
  joined_at?: number;
}

interface ActivityLog {
  id: string;
  team_id: string;
  user_id: string;
  action: 'profile_launched' | 'profile_closed' | 'profile_edited'
        | 'profile_created' | 'profile_deleted' | 'member_invited'
        | 'member_removed' | 'settings_changed';
  target_id: string;
  metadata: Record<string, any>;
  created_at: number;
}
```

### MODULE 8: Automation & API (Priority: P2)

| ID       | Fitur                   | Deskripsi                                  | Priority |
|:---------|:------------------------|:-------------------------------------------|:---------|
| AUTO-01  | Local REST API          | HTTP API untuk kontrol profil programmatic | P2       |
| AUTO-02  | Selenium Integration    | Endpoint WebDriver untuk setiap profil     | P2       |
| AUTO-03  | Puppeteer Integration   | CDP endpoint untuk setiap profil           | P2       |
| AUTO-04  | Playwright Integration  | Playwright connection string per profil    | P2       |
| AUTO-05  | Batch Automation        | Jalankan script di banyak profil sekaligus | P3       |
| AUTO-06  | Macro Recorder          | Record & replay user actions               | P3       |
| AUTO-07  | Webhook                 | Webhook notification saat profil event     | P2       |

**Local API Spec**

```
Base URL: http://localhost:36821/api/v1
Auth: Bearer JWT (24h expiry)
Rate Limit: 100 requests/minute per client

GET    /profiles                    # List all profiles
POST   /profiles                    # Create new profile
GET    /profiles/:id                # Get profile detail
PUT    /profiles/:id                # Update profile
DELETE /profiles/:id                # Delete profile
POST   /profiles/:id/launch         # Launch browser
POST   /profiles/:id/close          # Close browser
GET    /profiles/:id/cdp            # Get CDP WebSocket URL
POST   /profiles/:id/cookies        # Import cookies
GET    /profiles/:id/cookies        # Export cookies
GET    /profiles/:id/status         # Get running status

GET    /proxies                      # List all proxies
POST   /proxies/:id/check           # Check proxy health

GET    /system/health                # API health check
GET    /system/resources             # CPU/RAM/disk usage
```

### MODULE 9: Settings & Preferences (Priority: P0)

| ID      | Fitur                 | Deskripsi                                         | Priority |
|:--------|:----------------------|:--------------------------------------------------|:---------|
| SET-01  | Chromium Path         | Set custom Chromium/Chrome executable path        | P0       |
| SET-02  | Default Fingerprint   | Set default fingerprint template                  | P1       |
| SET-03  | Profile Storage Path  | Set folder penyimpanan data profil                | P0       |
| SET-04  | Language              | App language (EN, ID) via react-i18next           | P1       |
| SET-05  | Theme                 | Light/Dark/System theme                           | P0       |
| SET-06  | Startup Settings      | Auto-launch on system boot, minimize to tray      | P1       |
| SET-07  | Keyboard Shortcuts    | Customizable keyboard shortcuts                   | P2       |
| SET-08  | Auto Update           | Auto-check & install app updates                  | P0       |
| SET-09  | Cache Management      | Clear app cache, profile cache                    | P1       |
| SET-10  | Data Export           | Export all data for backup (ZIP format)           | P1       |
| SET-11  | Data Import           | Restore from backup ZIP                           | P1       |
| SET-12  | Telemetry Opt-in      | Toggle anonymous usage analytics                  | P0       |

**Internationalization (i18n) Configuration**

```
Library: react-i18next
Default language: English (en)
Supported languages v1.0: English (en), Bahasa Indonesia (id)
Future languages: Chinese Simplified (zh-CN), Vietnamese (vi)
Translation files: src/i18n/locales/{lang}.json
```

### MODULE 10: Dashboard & Analytics (Priority: P1)

```
+--------------------------------------------------------------+
|  DASHBOARD                                                   |
|                                                              |
|  +----------+  +----------+  +----------+  +----------+     |
|  |   124    |  |    23    |  |    15    |  |    86    |     |
|  |  Total   |  | Running  |  |  Errors  |  |  Idle    |     |
|  | Profiles |  | Browsers |  |          |  |          |     |
|  +----------+  +----------+  +----------+  +----------+     |
|                                                              |
|  +--------------------------------------+  +-------------+  |
|  |  Recent Activity                     |  |  Quick      |  |
|  |                                      |  |  Actions    |  |
|  |  - Profile "FB-01" opened    2m ago  |  |             |  |
|  |  - Profile "IG-03" closed    5m ago  |  | [+ New]     |  |
|  |  - Proxy US-02 went dead    10m ago  |  | [Launch All]|  |
|  |  - Profile "TT-07" created  15m ago  |  | [Close All] |  |
|  |  - Team member Andi joined   1h ago  |  | [Check Prox]|  |
|  +--------------------------------------+  +-------------+  |
|                                                              |
|  +------------------------------------------------------+   |
|  |  System Resources                                    |   |
|  |  CPU: ||||||||||||||||  45%                           |   |
|  |  RAM: ||||||||||||||||  62%  (9.8 GB / 16 GB)        |   |
|  |  Disk: |||||||||||||||  28%  (Profile: 4.2 GB)       |   |
|  +------------------------------------------------------+   |
+--------------------------------------------------------------+
```

---

# 4. UI/UX WIREFRAME & DESIGN SYSTEM

## 4.0 Design System

### Window Dimensions

```
Recommended size:  1920 x 1080 px (Full HD)
Default size:      1280 x 800 px
Minimum size:      1024 x 680 px
Sidebar width:     220 px (collapsed: 60 px)
Header height:     56 px
Status bar height: 32 px

Responsive Breakpoints:
  >= 1920px: 5 profile cards per row
  >= 1440px: 4 profile cards per row
  >= 1280px: 3 profile cards per row
  >= 1024px: 2 profile cards per row
```

### Color Palette

```
Brand Colors:
  Primary:       #6366F1 (Indigo 500)   -- Buttons, active states
  Primary Hover: #4F46E5 (Indigo 600)
  Secondary:     #8B5CF6 (Violet 500)   -- Accents

Dark Theme (Default):
  Background:  #0F0F14     Surface:    #1A1A24
  Surface 2:   #252532     Border:     #2E2E3A
  Text:        #F1F1F3     Text Muted: #9393A5

Light Theme:
  Background:  #F8F8FC     Surface:    #FFFFFF
  Surface 2:   #F1F1F5     Border:     #E2E2EA
  Text:        #1A1A24     Text Muted: #6B6B80

Status Colors:
  Running: #22C55E  Idle: #6B7280  Error: #EF4444
  Warning: #F59E0B  Info: #3B82F6
```

### Typography

```
Font Family: Inter (Google Fonts)
Fallback: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif

  Heading 1: 24px/700   Heading 2: 20px/600   Heading 3: 16px/600
  Body: 14px/400         Small: 12px/400        Caption: 11px/400
  Monospace: JetBrains Mono, 13px (IPs, ports, code)
```

### Spacing, Radius & Shadows

```
Spacing: xs:4px  sm:8px  md:12px  lg:16px  xl:24px  2xl:32px
Radius:  Small:6px  Medium:8px  Large:12px  Full:9999px
Shadows (Dark):
  Card: 0 1px 3px rgba(0,0,0,0.3)
  Modal: 0 8px 32px rgba(0,0,0,0.5)
  Dropdown: 0 4px 16px rgba(0,0,0,0.4)
```

### Component States

```
Buttons:
  Primary:   bg-primary text-white hover:bg-primary-hover
  Secondary: bg-surface-2 text-text hover:bg-border
  Danger:    bg-red-500/10 text-red-500 hover:bg-red-500/20
  Ghost:     bg-transparent text-text-muted hover:bg-surface-2
  Disabled:  opacity-50 cursor-not-allowed

Inputs:
  Default:  bg-surface border-border   Focus: border-primary ring-2
  Error:    border-red-500 ring-2      Disabled: bg-surface-2 opacity-50
```

### Icons & Notifications

```
Icon Library: Lucide React (https://lucide.dev)
Icon Sizes: 16px (inline), 20px (buttons), 24px (sidebar)

Toast Notifications:
  Position: Bottom-right, stacked (max 3)
  Auto-dismiss: 5 seconds
  Types: Success (green), Error (red), Warning (amber), Info (blue)
  Animation: slide-in right 200ms, fade-out 150ms
```

### Logo & Branding

```
Logo:
  Primary Logo:   "Cloneind" wordmark + icon
  Icon:           Abstract "C" shape with multiple layered silhouettes
                  (represents multiple identities/clones)
  Colors:         Gradient from #6366F1 (Indigo) to #8B5CF6 (Violet)

Logo Variants:
  Full (sidebar expanded):  Icon + "Cloneind" text (height: 32px)
  Compact (sidebar collapsed): Icon only (24x24 px)
  Favicon:                  Icon only (16x16, 32x32, 48x48)
  Splash Screen:            Centered icon (64x64) + text below

Logo File Format:
  SVG (primary, scalable)
  PNG (fallback: @1x, @2x, @3x)
  ICO (Windows app icon, multi-size)
  ICNS (macOS app icon)

Brand Voice:
  Tone: Professional, technical, trustworthy
  Language: Clean, concise, no jargon for UI labels
  Tagline: "One Machine. Unlimited Identities."
```

### Profile Card & Default View

```
Default View: Card (Grid) — switchable to Table or List

Profile Card Layout (each card ~240 x 180 px):
  +-----------------------------------+
  |  [Status Dot] Profile Name    ... |  <- context menu (...)
  |  Group: Facebook Ads              |
  |  [tag1] [tag2] [tag3]            |
  |                                   |
  |  OS: Win10  |  Chrome 122         |
  |  Proxy: US (SOCKS5) | 120ms      |
  |                                   |
  |  [  Launch  ]  [Edit] [Clone]    |
  +-----------------------------------+

Card States:
  Idle:     Default surface color, subtle border
  Running:  Left border green (#22C55E), glow effect
  Error:    Left border red (#EF4444)
  Selected: Primary border (#6366F1), checkbox checked

Table View Columns:
  [x] | Name | Status | OS | Browser | Proxy | Tags | Last Used | Actions

List View:
  Compact single-row per profile (icon + name + status + actions)

View Toggle: Top-right of profile toolbar (Grid | Table | List icons)
Default on first launch: Grid (Card) view
User preference saved in settings
```

### Animation & Transition Patterns

```
Page Transitions:
  Navigation between pages: fade (opacity 0->1, 150ms ease-out)
  No slide animations for page nav (feels faster)

Modal Animations:
  Open:  scale(0.95)->scale(1) + fade-in (200ms ease-out)
  Close: scale(1)->scale(0.95) + fade-out (150ms ease-in)
  Backdrop: fade-in dark overlay (150ms)

Sidebar:
  Expand/Collapse: width transition (200ms ease-in-out)
  Menu item hover: background-color (100ms)
  Active indicator: left border slide-in (150ms)

Profile Cards:
  Hover: translateY(-2px) + shadow increase (150ms)
  Status change: color transition (300ms)
  New card appear: fade-in + scale-up (200ms)
  Delete card: fade-out + scale-down (150ms)

Data Loading:
  Skeleton: pulse animation (1.5s infinite)
  Spinner: rotate 360deg (0.8s linear infinite)
  Progress bar: width transition (300ms)

Micro-interactions:
  Button click: scale(0.97) -> scale(1) (100ms)
  Toggle switch: translate + color (200ms)
  Checkbox: scale bounce (150ms)
  Dropdown open: max-height + fade (200ms)

Reduced Motion:
  If prefers-reduced-motion is set:
  - Disable all transform animations
  - Keep opacity transitions (reduced to 100ms)
  - No skeleton pulse, use static loading state
```

### Empty States

```
Each empty state includes: illustration + title + description + CTA button

Profiles Page (no profiles):
  +-------------------------------------------+
  |                                           |
  |          [Illustration: Browser           |
  |           windows floating]               |
  |                                           |
  |     No profiles yet                       |
  |     Create your first browser profile     |
  |     to get started.                       |
  |                                           |
  |     [+ Create First Profile]              |
  |                                           |
  +-------------------------------------------+

Proxy Page (no proxies):
  +-------------------------------------------+
  |          [Illustration: Shield            |
  |           with network nodes]             |
  |                                           |
  |     No proxies added                      |
  |     Add proxies to route your browser     |
  |     traffic through different IPs.        |
  |                                           |
  |     [+ Add Proxy]  [Import from File]     |
  +-------------------------------------------+

Groups Page (no groups):
  +-------------------------------------------+
  |          [Illustration: Folders]          |
  |                                           |
  |     No groups created                     |
  |     Organize your profiles into groups    |
  |     for easier management.               |
  |                                           |
  |     [+ Create Group]                      |
  +-------------------------------------------+

Trash Page (empty):
  +-------------------------------------------+
  |          [Illustration: Empty bin]        |
  |                                           |
  |     Trash is empty                        |
  |     Deleted profiles will appear here     |
  |     for 30 days before permanent removal. |
  +-------------------------------------------+

Extensions Page (no extensions):
  +-------------------------------------------+
  |          [Illustration: Puzzle pieces]    |
  |                                           |
  |     No extensions installed               |
  |     Install Chrome extensions to enhance  |
  |     your browser profiles.               |
  |                                           |
  |     [+ Install CRX File]                 |
  +-------------------------------------------+

Team Page (no team):
  +-------------------------------------------+
  |          [Illustration: People group]     |
  |                                           |
  |     No team yet                           |
  |     Create a team to collaborate with     |
  |     your colleagues on shared profiles.   |
  |                                           |
  |     [+ Create Team]                       |
  +-------------------------------------------+

Search Results (no match):
  +-------------------------------------------+
  |          [Illustration: Magnifying glass] |
  |                                           |
  |     No results found                      |
  |     Try adjusting your search or filters. |
  |                                           |
  |     [Clear Filters]                       |
  +-------------------------------------------+

Illustration Style:
  - Line art with primary color (#6366F1) accents
  - Minimal, modern, consistent style
  - Size: 120x120 px
  - Format: SVG (animated subtle float on idle)
```

## 4.1 Login Screen

```
+----------------------------------------------------------------------+
|                                                                      |
|                     +----------------------------+                   |
|                     |      CLONEIND LOGO         |                   |
|                     |  "One Machine. Unlimited   |                   |
|                     |       Identities."         |                   |
|                     |                            |                   |
|                     |  Email:                    |                   |
|                     |  [user@email.com         ] |                   |
|                     |  Password:                 |                   |
|                     |  [**************      [o]] |                   |
|                     |  [x] Remember me           |                   |
|                     |                            |                   |
|                     |  [        Login          ] |                   |
|                     |  -------- or ----------    |                   |
|                     |  [G  Continue with Google] |                   |
|                     |                            |                   |
|                     |  Forgot password?          |                   |
|                     |  Don't have account?       |                   |
|                     |  Register                  |                   |
|                     +----------------------------+                   |
|                         v1.0.0  |  Terms  |  Privacy                 |
+----------------------------------------------------------------------+
```

## 4.2 Registration Screen

```
+----------------------------------------------------------------------+
|                     +----------------------------+                   |
|                     |      CLONEIND LOGO         |                   |
|                     |    Create your account     |                   |
|                     |                            |                   |
|                     |  Full Name:                |                   |
|                     |  [                       ] |                   |
|                     |  Email:                    |                   |
|                     |  [                       ] |                   |
|                     |  Password:                 |                   |
|                     |  [                       ] |                   |
|                     |  Strength: [||||      ] OK |                   |
|                     |  Confirm Password:         |                   |
|                     |  [                       ] |                   |
|                     |                            |                   |
|                     |  [x] I agree to Terms &    |                   |
|                     |      Privacy Policy        |                   |
|                     |                            |                   |
|                     |  [    Create Account     ] |                   |
|                     |  Already have an account?  |                   |
|                     |  Login                     |                   |
|                     +----------------------------+                   |
+----------------------------------------------------------------------+
```

## 4.3 Main Layout (Profiles Page)

```
+----------------------------------------------------------------------+
|  Cloneind                                            -  []  x        |
+----------------------------------------------------------------------+
|          |  +----------------------------------------------------+  |
|  Menu    |  |  Search profiles...    [+ New Profile] [Quick]     |  |
|          |  +----------------------------------------------------+  |
| +------+ |                                                         |
| | Dash | |  +-------------------------------------------------+    |
| |      | |  |  All Profiles (124)    Tags v   Group v   Sort v|    |
| | Prof |>|  +-------------------------------------------------+    |
| |      | |  |                                                 |    |
| | Prox | |  |  +-------------+  +-------------+  +--------+  |    |
| |      | |  |  | FB Ads 01   |  | FB Ads 02   |  | IG-01  |  |    |
| | Grou | |  |  | Running     |  | Idle        |  | Idle   |  |    |
| |      | |  |  | US | SOCKS5 |  | UK | HTTP   |  | SG|HTTP|  |    |
| | Tras | |  |  | Win10|Chrome |  | Mac| Chrome |  | Win|Chr|  |    |
| |      | |  |  |[Stop] [Edit]|  |[Run]  [Edit]|  |[R] [Ed]|  |    |
| | Exte | |  |  +-------------+  +-------------+  +--------+  |    |
| | Auto | |  +-------------------------------------------------+    |
| | Team | |                                                         |
| | Sett | |  +-------------------------------------------------+    |
| +------+ |  |  CPU: 23%  |  RAM: 4.2GB  |  Profiles: 3 running|   |
|          |  +-------------------------------------------------+    |
+----------------------------------------------------------------------+
```

## 4.4 Profile Creation Modal

```
+--------------------------------------------------------------+
|  Create New Profile                                     x    |
+--------------------------------------------------------------+
|  Profile Name: [FB Ads Account 01                    ]       |
|  Group:        [Facebook Ads                    v    ]       |
|  Tags:         [facebook] [ads] [US] [+ Add Tag      ]      |
|                                                              |
|  +--- OS & Browser -------------------------------------+   |
|  | OS:  (o) Win10  ( ) Win11  ( ) Mac13  ( ) Mac14      |   |
|  | Browser: [Chrome 122       v]                        |   |
|  | UA:      [Auto-generated   v]                        |   |
|  +-------------------------------------------------------+   |
|  +--- Proxy ------------------------------------------------+|
|  | Type: (o) None ( ) HTTP ( ) SOCKS4 ( ) SOCKS5            ||
|  | Host: [                    ] Port: [       ]             ||
|  | User: [                    ] Pass: [       ]             ||
|  | [Check Proxy]     Status: Alive (120ms, US)              ||
|  +-----------------------------------------------------------+|
|  +--- Fingerprint -------------------------------------------+|
|  | Preset: [Auto Generate (Recommended)    v]                ||
|  | Screen: 1920x1080 | TZ: America/New_York | Lang: en-US   ||
|  | WebRTC: Disabled | Canvas: Noise | WebGL: Noise          ||
|  | Audio: Noise | Geo: 40.71,-74.00 | Fonts: 12 random      ||
|  | Hardware: 4 cores, 8GB RAM                                ||
|  | [Advanced Settings]                                       ||
|  +-----------------------------------------------------------+|
|  +--- Startup URLs ------------------------------------------+|
|  | [https://facebook.com                            ] [-]    ||
|  | [+ Add URL]                                               ||
|  +-----------------------------------------------------------+|
|  +--- Cookies ------------------------------------------------+|
|  | [Import Cookie File]  or  [Paste Cookie JSON]             ||
|  | Format: Auto-detect (JSON / Netscape / Base64)            ||
|  +-----------------------------------------------------------+|
|                    [Cancel]        [Create Profile]           |
+--------------------------------------------------------------+
```

## 4.5 Proxy Management Page

```
+----------------------------------------------------------------------+
| +------+ |  +----------------------------------------------------+  |
| | Prox |>|  |  Search proxies...   [+ Add Proxy] [Import] [Check]|  |
| +------+ |  +----------------------------------------------------+  |
|          |  +-------------------------------------------------+    |
|          |  |  All Proxies (45)   Status v  Country v  Type v |    |
|          |  +-------------------------------------------------+    |
|          |  | [x] | Name    | Type   | Host:Port    | Status   |   |
|          |  |-----+---------+--------+--------------+----------|   |
|          |  | [ ] | US-01   | SOCKS5 | 1.2.3.4:1080 | Alive    |   |
|          |  | [ ] | UK-02   | HTTP   | 3.4.5.6:8080 | Alive    |   |
|          |  | [ ] | SG-03   | SOCKS5 | 5.6.7.8:1080 | Dead     |   |
|          |  | [ ] | Resi-1  | HTTP   | res.pro:3128 | Slow     |   |
|          |  +-------------------------------------------------+    |
|          |  Selected: 0  [Check Selected] [Delete Selected]        |
+----------------------------------------------------------------------+
```

## 4.6 Groups Page

```
+----------------------------------------------------------------------+
| +------+ |  Manage Groups                    [+ New Group]           |
| | Grou |>|                                                           |
| +------+ |  +---------------------------+                           |
|          |  | Facebook Ads      (32)   | [Edit] [Delete]           |
|          |  | Color: Blue   Icon: fb   |                           |
|          |  +---------------------------+                           |
|          |  | Instagram         (18)   | [Edit] [Delete]           |
|          |  | Color: Purple  Icon: ig  |                           |
|          |  +---------------------------+                           |
|          |  | E-Commerce        (45)   | [Edit] [Delete]           |
|          |  | Color: Green  Icon: cart |                           |
|          |  +---------------------------+                           |
+----------------------------------------------------------------------+
```

## 4.7 Trash Page

```
+----------------------------------------------------------------------+
| +------+ |  Trash (5 profiles)                   [Empty Trash]       |
| | Tras |>|  +-------------------------------------------------+    |
| +------+ |  | Name        | Deleted On   | Days Left | Action   |   |
|          |  |-------------+--------------+-----------+-----------|   |
|          |  | FB Ads 99   | 2025-01-15   | 22 days   | [Restore] |   |
|          |  | IG Test 03  | 2025-01-20   | 27 days   | [Restore] |   |
|          |  | Old Profile | 2025-01-05   | 12 days   | [Restore] |   |
|          |  +-------------------------------------------------+    |
|          |  Note: Profiles auto-deleted after 30 days in trash      |
+----------------------------------------------------------------------+
```

## 4.8 Settings Page

```
+----------------------------------------------------------------------+
| +------+ |  Settings                                                 |
| | Sett |>|  [General] [Browser] [Appearance] [Account] [About]      |
| +------+ |                                                           |
|          |  +--- General ----------------------------------------+   |
|          |  |  Language:         [English             v]          |   |
|          |  |  Auto-launch:      [ ] Start on system boot        |   |
|          |  |  Minimize to tray: [x] Minimize instead of close   |   |
|          |  |  Telemetry:        [ ] Send anonymous analytics     |   |
|          |  +----------------------------------------------------+   |
|          |  +--- Browser -----------------------------------------+   |
|          |  |  Chromium Path:  [C:\...\chromium\chrome.exe     ]  |   |
|          |  |                  [Browse] [Auto-Download]           |   |
|          |  |  Version:        122.0.6261.94 (Up to date)        |   |
|          |  |  Profile Storage: [C:\...\profiles\             ]  |   |
|          |  |                   [Browse]  Total: 4.2 GB          |   |
|          |  |  Default Fingerprint:                              |   |
|          |  |    OS: [Windows 10 v]  Browser: [Latest Chrome v]  |   |
|          |  |    WebRTC: [Disabled v]                            |   |
|          |  +----------------------------------------------------+   |
|          |  +--- Appearance --------------------------------------+   |
|          |  |  Theme:    (o) Dark  ( ) Light  ( ) System         |   |
|          |  |  Sidebar:  (o) Expanded  ( ) Collapsed             |   |
|          |  |  View:     (o) Grid  ( ) Table  ( ) List           |   |
|          |  +----------------------------------------------------+   |
|          |  +--- Account -----------------------------------------+   |
|          |  |  Email: user@example.com                            |   |
|          |  |  Plan:  Pro ($39/mo)  [Manage Plan]                |   |
|          |  |  Devices: 2/3        [Manage Devices]              |   |
|          |  |  [Export All Data]    [Delete Account]              |   |
|          |  +----------------------------------------------------+   |
+----------------------------------------------------------------------+
```

## 4.9 Extensions Page

```
+----------------------------------------------------------------------+
| +------+ |  Extensions (4)                    [+ Install CRX]        |
| | Exte |>|                                                           |
| +------+ |  +--- Global Extensions (all profiles) ------------------+|
|          |  |  [x] uBlock Origin    v1.56.0   [Remove]              ||
|          |  |  [x] EditThisCookie   v1.6.3    [Remove]              ||
|          |  +-------------------------------------------------------+|
|          |  +--- Per-Profile Extensions -----------------------------+|
|          |  |  [ ] MetaMask         v11.0.0  [Remove]               ||
|          |  |      Assigned to: FB Ads 01, FB Ads 02                ||
|          |  |  [ ] Google Translate  v2.0.13  [Remove]              ||
|          |  |      Assigned to: All JP profiles                     ||
|          |  +-------------------------------------------------------+|
+----------------------------------------------------------------------+
```

## 4.10 Chromium Setup Dialog (First Launch)

```
+--------------------------------------------------------------+
|  Chromium Browser Setup                                 x    |
+--------------------------------------------------------------+
|  Cloneind needs Chromium to launch browser profiles.         |
|                                                              |
|  (o) Auto-download Chromium (Recommended, ~200MB)            |
|      Path: C:\Users\...\Cloneind\chromium\               |
|                                                              |
|  ( ) Use existing Chrome/Chromium installation               |
|      [Browse for chrome.exe                         ]        |
|                                                              |
|  ( ) Skip for now (profiles cannot be launched)              |
|                                                              |
|  +--- Download Progress ------------------------------------+|
|  |  Downloading Chromium 122.0.6261.94...                   ||
|  |  [||||||||||||||||||||||||              ] 68%  136/200MB ||
|  |  Speed: 2.4 MB/s  |  ETA: 27 seconds                    ||
|  +----------------------------------------------------------+|
|                    [Cancel]        [Continue]                 |
+--------------------------------------------------------------+
```

## 4.11 Accessibility Requirements

```
Standard: WCAG 2.1 Level AA (Target)

Keyboard Navigation:
  - All elements reachable via Tab key
  - Enter/Space to activate buttons
  - Escape to close modals/dropdowns
  - Arrow keys for grid/list navigation
  - Ctrl+K: Global search  |  Ctrl+N: New profile

Screen Reader:
  - aria-label on all buttons/inputs
  - aria-live regions for dynamic updates
  - Profile status changes announced

Visual:
  - Contrast ratio 4.5:1 minimum
  - Focus ring: 2px visible indicator
  - Status uses icon + text (not color alone)
  - Respect prefers-reduced-motion setting
  - Option to disable animations in Settings
```

## 4.12 UX Interaction Patterns

### Default Keyboard Shortcuts

```
Global:
  Ctrl+K          Open global search
  Ctrl+N          Create new profile
  Ctrl+Shift+N    Quick create (1-click)
  Ctrl+Q          Quit application
  F5              Refresh profile list
  F11             Toggle fullscreen

Profile List:
  Enter            Launch selected profile
  Delete           Move to trash (with confirmation)
  Ctrl+D           Duplicate/Clone profile
  Ctrl+E           Edit selected profile
  Ctrl+A           Select all profiles
  Escape           Deselect all
  Arrow Keys       Navigate grid/table
  Space            Toggle select current profile

Sidebar:
  Ctrl+B           Toggle sidebar expand/collapse
  Ctrl+1..9        Navigate to sidebar menu item (1=Dash, 2=Prof, etc.)

Modal:
  Escape           Close modal
  Ctrl+Enter       Submit/Confirm (Create Profile, Save, etc.)
  Tab              Navigate between fields

All shortcuts customizable in Settings > Keyboard Shortcuts
```

### Context Menu (Right-click on Profile Card)

```
+---------------------------+
| Launch                    |   <- Bold, primary action
| Launch in Incognito       |
|---------------------------|
| Edit Profile              |
| Clone Profile             |
| Move to Group >           |   <- Submenu with group list
|   Facebook Ads            |
|   Instagram               |
|   + Create New Group      |
|---------------------------|
| Add Tag >                 |
| Share with Team >         |
|---------------------------|
| Copy Fingerprint          |
| Export Profile (.cloneind)|
| Import Cookies            |
| Export Cookies             |
|---------------------------|
| Lock/Unlock Profile       |
| Move to Trash             |   <- Red text
+---------------------------+

Context menu on Proxy row:
+---------------------------+
| Check Proxy               |
| Edit Proxy                |
| Copy (host:port:user:pass)|
| Assign to Profile >       |
| Delete                    |
+---------------------------+
```

### Bulk Selection

```
Selection Methods:
  Click:           Select single item (deselect others)
  Ctrl+Click:      Toggle individual item selection
  Shift+Click:     Select range (from last selected to clicked)
  Ctrl+A:          Select all visible items
  Escape:          Deselect all
  Checkbox:        Toggle individual (in table view)
  Header Checkbox: Select/deselect all (in table view)

Bulk Action Toolbar (appears when 2+ items selected):
  +----------------------------------------------------------------+
  |  3 profiles selected    [Launch] [Close] [Move] [Tag] [Delete] |
  +----------------------------------------------------------------+

Bulk Actions Available:
  - Launch All:    Launch selected profiles (max 20 at once)
  - Close All:     Close running browsers
  - Move to Group: Move to selected group
  - Add Tag:       Add tag to all selected
  - Remove Tag:    Remove tag from all selected
  - Delete:        Move all to trash (with confirmation)
  - Export:        Export selected as .cloneind file
  - Assign Proxy:  Assign same proxy to all selected
```

### Drag & Drop

```
Supported Drag & Drop:
  1. Profile Card -> Group (sidebar)
     Effect: Move profile to that group
     Visual: Ghost card follows cursor, group highlights on hover

  2. Profile Card -> Profile Card
     Effect: Reorder within grid (custom sort)
     Visual: Drop indicator line between cards

  3. Proxy row -> Profile Card
     Effect: Assign proxy to profile
     Visual: Profile card glows with primary color

  4. File -> Proxy List (from OS file explorer)
     Effect: Import proxy file (auto-detect format)
     Accepted: .txt, .csv

  5. File -> Profile area
     Effect: Import cookies or .cloneind file
     Accepted: .json, .txt, .cloneind

  6. Group -> Group (sidebar)
     Effect: Reorder groups
     Visual: Drop indicator line between groups

Drag Feedback:
  - Drag handle icon on hover (grip dots)
  - Ghost element at 80% opacity
  - Drop zone highlight with dashed border
  - Invalid drop: red overlay + "not allowed" cursor
```

---

# 5. TECHNICAL ARCHITECTURE

## 5.1 Browser Launch Flow

```
User clicks "Launch" on Profile Card
            |
            v
+-----------------------+
|  Tauri Frontend (TS)  |
|  invoke('launch')     |
+-----------------------+
            | IPC Call
            v
+-----------------------------------------------+
|  Tauri Backend (Rust)                         |
|                                               |
|  1. Load profile from SQLite                  |
|  2. Validate Chromium installation            |
|  3. Generate Chrome launch flags              |
|  4. Prepare user-data-dir                     |
|  5. Install fingerprint extension (MV3)       |
|  6. Write extension config (fingerprint.json) |
|  7. Launch Chrome process                     |
|  8. Register PID in process monitor           |
|  9. Start heartbeat checker (every 5s)        |
|  10. Return CDP WebSocket URL                 |
+-----------------------------------------------+
                        |
                        v
+-----------------------------------------------+
|  Chrome/Chromium Process                      |
|                                               |
|  Flags:                                       |
|  --user-data-dir=./profiles/{id}              |
|  --proxy-server=socks5://1.2.3.4:1080         |
|  --lang=en-US                                 |
|  --timezone=America/New_York                  |
|  --disable-background-networking              |
|  --load-extension=./extensions/fingerprint    |
|  --no-first-run                               |
|  --no-default-browser-check                   |
|  --remote-debugging-port={random_port}        |
|  --disable-features=IsolateOrigins            |
|  --disable-site-isolation-trials              |
|                                               |
|  +---------------------------------------+   |
|  |  Fingerprint Extension (Manifest V3)  |   |
|  |                                       |   |
|  |  manifest.json:                       |   |
|  |  - manifest_version: 3                |   |
|  |  - permissions: ["scripting",         |   |
|  |    "declarativeNetRequest",           |   |
|  |    "storage"]                         |   |
|  |  - content_scripts:                   |   |
|  |    - run_at: "document_start"         |   |
|  |    - matches: ["<all_urls>"]          |   |
|  |    - world: "MAIN"                    |   |
|  |                                       |   |
|  |  content.js (injected at doc_start):  |   |
|  |  - Override navigator properties      |   |
|  |  - Inject Canvas noise               |   |
|  |  - Inject WebGL noise                |   |
|  |  - Inject AudioContext noise          |   |
|  |  - Override Screen properties         |   |
|  |  - Block/Spoof WebRTC                 |   |
|  |  - Override Geolocation API           |   |
|  |  - Override Font enumeration          |   |
|  |  - Override ClientRects               |   |
|  |                                       |   |
|  |  background.js (service_worker):      |   |
|  |  - Modify HTTP headers via            |   |
|  |    declarativeNetRequest              |   |
|  |  - Inject timezone header             |   |
|  |  - Modify Accept-Language             |   |
|  |  - Anti-extension-detection hooks     |   |
|  |                                       |   |
|  |  config.json (per-profile):           |   |
|  |  - All fingerprint values             |   |
|  |  - Noise seeds                        |   |
|  |  - Proxy config                       |   |
|  +---------------------------------------+   |
+-----------------------------------------------+
```

## 5.2 Database Schema (SQLite)

```sql
-- =============================================
-- CLONEIND DATABASE SCHEMA (SQLite 3.x)
-- Version: 2.0
-- =============================================

CREATE TABLE users (
    id TEXT PRIMARY KEY,
    email TEXT UNIQUE NOT NULL,
    name TEXT NOT NULL,
    plan TEXT DEFAULT 'free',
    plan_expires_at INTEGER,
    max_profiles INTEGER DEFAULT 10,
    last_license_check INTEGER,    -- For offline grace period
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Device binding table (AUTH-07)
CREATE TABLE devices (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    device_name TEXT NOT NULL,
    os TEXT NOT NULL,               -- 'windows' | 'macos'
    os_version TEXT NOT NULL,
    hardware_id TEXT NOT NULL,      -- Unique hardware fingerprint
    last_active INTEGER NOT NULL,
    ip_address TEXT,
    is_current INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE TABLE profiles (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    group_id TEXT,
    notes TEXT,
    status TEXT DEFAULT 'idle',
    pid INTEGER,
    debug_port INTEGER,             -- CDP remote debugging port
    browser_type TEXT DEFAULT 'chromium',
    startup_urls TEXT,              -- JSON array
    fingerprint TEXT NOT NULL,      -- JSON object
    proxy_id TEXT,
    cookies TEXT,                   -- JSON array (encrypted at rest)
    extensions TEXT,                -- JSON array of extension IDs
    user_data_dir TEXT NOT NULL,
    profile_size_mb REAL DEFAULT 0,
    is_locked INTEGER DEFAULT 0,
    is_deleted INTEGER DEFAULT 0,
    deleted_at INTEGER,
    last_opened_at INTEGER,
    sync_version INTEGER DEFAULT 0, -- For cloud sync conflict resolution
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (group_id) REFERENCES groups(id),
    FOREIGN KEY (proxy_id) REFERENCES proxies(id)
);

CREATE TABLE groups (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    color TEXT DEFAULT '#3B82F6',
    icon TEXT DEFAULT 'folder',
    parent_id TEXT,
    sort_order INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL
);

CREATE TABLE tags (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    color TEXT DEFAULT '#6B7280',
    created_at INTEGER NOT NULL
);

CREATE TABLE profile_tags (
    profile_id TEXT NOT NULL,
    tag_id TEXT NOT NULL,
    PRIMARY KEY (profile_id, tag_id),
    FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
);

CREATE TABLE proxies (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    name TEXT,
    type TEXT NOT NULL,
    host TEXT NOT NULL,
    port INTEGER NOT NULL,
    username TEXT,
    password TEXT,              -- Encrypted (AES-256-GCM)
    country TEXT,
    city TEXT,
    isp TEXT,
    detected_ip TEXT,
    status TEXT DEFAULT 'unchecked',
    latency_ms INTEGER,
    last_checked_at INTEGER,
    group_id TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE proxy_groups (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    color TEXT DEFAULT '#6B7280',
    created_at INTEGER NOT NULL
);

CREATE TABLE extensions (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    version TEXT,
    crx_path TEXT NOT NULL,
    is_global INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL
);

CREATE TABLE teams (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    owner_id TEXT NOT NULL,
    max_members INTEGER DEFAULT 5,
    created_at INTEGER NOT NULL
);

CREATE TABLE team_members (
    team_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    role TEXT DEFAULT 'member',
    invited_at INTEGER NOT NULL,
    joined_at INTEGER,
    PRIMARY KEY (team_id, user_id)
);

CREATE TABLE team_profile_access (
    team_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    profile_id TEXT NOT NULL,
    permission TEXT DEFAULT 'use',   -- 'use' | 'edit' | 'admin'
    PRIMARY KEY (team_id, user_id, profile_id)
);

CREATE TABLE activity_logs (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    team_id TEXT,
    action TEXT NOT NULL,
    target_type TEXT,               -- 'profile' | 'proxy' | 'member' | 'settings'
    target_id TEXT,
    metadata TEXT,                  -- JSON
    created_at INTEGER NOT NULL
);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Sync tracking table (cloud sync)
CREATE TABLE sync_queue (
    id TEXT PRIMARY KEY,
    entity_type TEXT NOT NULL,      -- 'profile' | 'proxy' | 'group' | 'tag'
    entity_id TEXT NOT NULL,
    action TEXT NOT NULL,           -- 'create' | 'update' | 'delete'
    payload TEXT,                   -- JSON of changes
    status TEXT DEFAULT 'pending',  -- 'pending' | 'syncing' | 'synced' | 'failed'
    retry_count INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL,
    synced_at INTEGER
);

-- App crash/error log
CREATE TABLE error_logs (
    id TEXT PRIMARY KEY,
    level TEXT NOT NULL,            -- 'error' | 'warn' | 'info'
    source TEXT NOT NULL,           -- 'browser' | 'proxy' | 'sync' | 'system'
    message TEXT NOT NULL,
    stack_trace TEXT,
    context TEXT,                   -- JSON metadata
    created_at INTEGER NOT NULL
);

-- Indexes
CREATE INDEX idx_profiles_user ON profiles(user_id);
CREATE INDEX idx_profiles_group ON profiles(group_id);
CREATE INDEX idx_profiles_status ON profiles(status);
CREATE INDEX idx_profiles_deleted ON profiles(is_deleted);
CREATE INDEX idx_proxies_user ON proxies(user_id);
CREATE INDEX idx_proxies_group ON proxies(group_id);
CREATE INDEX idx_activity_user ON activity_logs(user_id);
CREATE INDEX idx_activity_created ON activity_logs(created_at);
CREATE INDEX idx_devices_user ON devices(user_id);
CREATE INDEX idx_sync_queue_status ON sync_queue(status);
CREATE INDEX idx_error_logs_created ON error_logs(created_at);
CREATE INDEX idx_profile_tags_tag ON profile_tags(tag_id);
```

## 5.3 Folder Structure

```
cloneind/
|-- src/                          # Frontend (TypeScript + React)
|   |-- assets/
|   |   |-- icons/
|   |   |-- images/
|   |-- components/
|   |   |-- ui/                   # Shadcn components
|   |   |   |-- button.tsx
|   |   |   |-- dialog.tsx
|   |   |   |-- input.tsx
|   |   |   |-- select.tsx
|   |   |   |-- table.tsx
|   |   |   |-- toast.tsx
|   |   |-- layout/
|   |   |   |-- Sidebar.tsx
|   |   |   |-- Header.tsx
|   |   |   |-- MainLayout.tsx
|   |   |   |-- StatusBar.tsx
|   |   |-- profiles/
|   |   |   |-- ProfileCard.tsx
|   |   |   |-- ProfileGrid.tsx
|   |   |   |-- ProfileTable.tsx
|   |   |   |-- CreateProfileModal.tsx
|   |   |   |-- EditProfileModal.tsx
|   |   |   |-- BatchCreateModal.tsx
|   |   |   |-- FingerprintEditor.tsx
|   |   |   |-- CookieImporter.tsx
|   |   |   |-- ProfileToolbar.tsx
|   |   |-- proxy/
|   |   |   |-- ProxyList.tsx
|   |   |   |-- AddProxyModal.tsx
|   |   |   |-- ProxyChecker.tsx
|   |   |   |-- ImportProxyModal.tsx
|   |   |-- team/
|   |   |   |-- TeamDashboard.tsx
|   |   |   |-- InviteMemberModal.tsx
|   |   |   |-- MemberList.tsx
|   |   |   |-- ActivityLog.tsx
|   |   |-- settings/
|   |       |-- GeneralSettings.tsx
|   |       |-- BrowserSettings.tsx
|   |       |-- AppearanceSettings.tsx
|   |       |-- AccountSettings.tsx
|   |-- pages/
|   |   |-- Dashboard.tsx
|   |   |-- Profiles.tsx
|   |   |-- Proxy.tsx
|   |   |-- Groups.tsx
|   |   |-- Trash.tsx
|   |   |-- Extensions.tsx
|   |   |-- Automation.tsx
|   |   |-- Team.tsx
|   |   |-- Settings.tsx
|   |   |-- Login.tsx
|   |   |-- Register.tsx
|   |-- stores/
|   |   |-- useProfileStore.ts
|   |   |-- useProxyStore.ts
|   |   |-- useTeamStore.ts
|   |   |-- useSettingsStore.ts
|   |   |-- useAuthStore.ts
|   |   |-- useUIStore.ts
|   |-- hooks/
|   |   |-- useProfiles.ts
|   |   |-- useProxy.ts
|   |   |-- useTauriCommand.ts
|   |   |-- useSystemResources.ts
|   |   |-- useKeyboardShortcuts.ts
|   |-- lib/
|   |   |-- tauri.ts
|   |   |-- fingerprint.ts
|   |   |-- cookie-parser.ts
|   |   |-- validators.ts
|   |   |-- formatters.ts
|   |   |-- constants.ts
|   |-- i18n/                     # Internationalization
|   |   |-- index.ts
|   |   |-- locales/
|   |       |-- en.json           # English translations
|   |       |-- id.json           # Indonesian translations
|   |-- types/
|   |   |-- profile.ts
|   |   |-- proxy.ts
|   |   |-- fingerprint.ts
|   |   |-- team.ts
|   |   |-- settings.ts
|   |-- styles/
|   |   |-- globals.css
|   |-- App.tsx
|   |-- main.tsx
|   |-- vite-env.d.ts
|
|-- src-tauri/                    # Backend (Rust)
|   |-- src/
|   |   |-- main.rs
|   |   |-- lib.rs
|   |   |-- commands/
|   |   |   |-- mod.rs
|   |   |   |-- profile.rs
|   |   |   |-- browser.rs
|   |   |   |-- proxy.rs
|   |   |   |-- fingerprint.rs
|   |   |   |-- cookie.rs
|   |   |   |-- extension.rs
|   |   |   |-- team.rs
|   |   |   |-- settings.rs
|   |   |   |-- auth.rs
|   |   |   |-- system.rs
|   |   |-- db/
|   |   |   |-- mod.rs
|   |   |   |-- connection.rs
|   |   |   |-- migrations.rs
|   |   |   |-- profile_repo.rs
|   |   |   |-- proxy_repo.rs
|   |   |   |-- settings_repo.rs
|   |   |-- browser/
|   |   |   |-- mod.rs
|   |   |   |-- launcher.rs
|   |   |   |-- flags.rs
|   |   |   |-- process.rs
|   |   |   |-- cdp.rs
|   |   |   |-- chromium_manager.rs   # Chromium download & update
|   |   |-- fingerprint/
|   |   |   |-- mod.rs
|   |   |   |-- generator.rs
|   |   |   |-- useragent.rs
|   |   |   |-- screen.rs
|   |   |   |-- webgl.rs
|   |   |   |-- fonts.rs
|   |   |   |-- timezone.rs
|   |   |   |-- validator.rs
|   |   |-- cloud/                     # Cloud sync module
|   |   |   |-- mod.rs
|   |   |   |-- sync_engine.rs
|   |   |   |-- conflict_resolver.rs
|   |   |   |-- queue_processor.rs
|   |   |-- crypto/
|   |   |   |-- mod.rs
|   |   |   |-- aes.rs
|   |   |-- proxy/
|   |   |   |-- mod.rs
|   |   |   |-- checker.rs
|   |   |   |-- geoip.rs
|   |   |-- monitor/                   # Process & error monitoring
|   |   |   |-- mod.rs
|   |   |   |-- process_monitor.rs
|   |   |   |-- error_handler.rs
|   |   |   |-- crash_reporter.rs
|   |   |-- utils/
|   |       |-- mod.rs
|   |       |-- logger.rs
|   |       |-- paths.rs
|   |-- extensions/
|   |   |-- cloneind-fingerprint/
|   |       |-- manifest.json          # Manifest V3
|   |       |-- service_worker.js      # Background service worker
|   |       |-- content.js             # Content script (MAIN world)
|   |       |-- config.json            # Per-profile fingerprint config
|   |       |-- rules.json             # declarativeNetRequest rules
|   |-- migrations/
|   |   |-- 001_initial.sql
|   |   |-- 002_add_devices.sql
|   |   |-- 003_add_sync_queue.sql
|   |-- Cargo.toml
|   |-- tauri.conf.json
|   |-- build.rs
|   |-- icons/
|
|-- tests/
|   |-- fingerprint.test.ts
|   |-- proxy.test.ts
|   |-- profile.test.ts
|   |-- cookie-parser.test.ts
|-- docs/
|   |-- PreRequirementDocument.md
|   |-- API.md
|   |-- CHANGELOG.md
|-- package.json
|-- tsconfig.json
|-- tailwind.config.js
|-- vite.config.ts
|-- .eslintrc.js
|-- .prettierrc
|-- .gitignore
|-- .github/
|   |-- workflows/
|       |-- ci.yml                 # CI/CD pipeline
|       |-- release.yml            # Release automation
|-- README.md
```


## 5.4 Fingerprint Realistic Data Sources

```
User-Agent Database:
  Source: Real Chrome stable releases from chromiumdash.appspot.com
  Update: Sync with every new Chrome stable release
  Pool: Last 5 Chrome versions x 4 OS variants = ~20 UA strings
  Format: Stored in src-tauri/data/useragents.json

Screen Resolutions (by OS):
  Windows:  1920x1080 (67%), 1366x768 (12%), 2560x1440 (8%),
            1536x864 (5%), 1440x900 (4%), 3840x2160 (4%)
  macOS:    1440x900 (30%), 2560x1600 (25%), 1920x1080 (20%),
            2880x1800 (15%), 3024x1964 (10%)
  Source:   StatCounter GlobalStats (updated quarterly)

WebGL Vendor/Renderer Combinations:
  Database of 50+ real GPU combos per OS:
    Windows: Intel HD/UHD/Iris, NVIDIA GTX/RTX, AMD Radeon
    macOS:   Apple M1/M2/M3 GPU, Intel Iris Plus/Pro
  Source:   Aggregated from real browser telemetry
  Storage:  src-tauri/data/webgl_profiles.json

Font Lists (per OS):
  Windows 10: 180+ common fonts (Arial, Calibri, Consolas, etc.)
  Windows 11: 190+ fonts (+ new Segoe UI Variable, etc.)
  macOS 13:   90+ fonts (SF Pro, Helvetica Neue, etc.)
  macOS 14:   95+ fonts
  Strategy:   Random subset of 30-60 fonts per profile (realistic)
  Storage:    src-tauri/data/fonts/{os}.json

Hardware Combinations:
  CPU cores: 2, 4, 6, 8, 12, 16 (weighted by popularity)
  RAM:       2, 4, 8, 16, 32 GB (weighted by popularity)
  Rule:      Must be consistent with OS (e.g., Mac M2 = 8+ cores)

Timezone/Geolocation:
  Auto-match proxy country when proxy is assigned
  Database: src-tauri/data/geo_timezones.json
  Fallback: UTC if no proxy or unknown country

Consistency Validation:
  Before saving fingerprint, validator checks:
  - UA matches selected OS + browser version
  - Screen resolution is realistic for OS
  - GPU is realistic for OS
  - Fonts match OS
  - Hardware specs are consistent (e.g., 16GB RAM + 2 cores is unusual)
  - Timezone matches geolocation country
```

## 5.5 Tauri IPC Commands (Frontend -> Backend)

```
// ===== PROFILE COMMANDS =====
#[tauri::command] create_profile(config: CreateProfileRequest) -> Result<BrowserProfile>
#[tauri::command] get_profile(id: String) -> Result<BrowserProfile>
#[tauri::command] list_profiles(filter: ProfileFilter) -> Result<Vec<BrowserProfile>>
#[tauri::command] update_profile(id: String, update: UpdateProfileRequest) -> Result<BrowserProfile>
#[tauri::command] delete_profile(id: String) -> Result<()>          // soft delete
#[tauri::command] restore_profile(id: String) -> Result<()>
#[tauri::command] permanent_delete_profile(id: String) -> Result<()>
#[tauri::command] clone_profile(id: String) -> Result<BrowserProfile>
#[tauri::command] batch_create_profiles(config: BatchCreateRequest) -> Result<Vec<BrowserProfile>>
#[tauri::command] export_profiles(ids: Vec<String>, path: String) -> Result<String>
#[tauri::command] import_profiles(path: String) -> Result<Vec<BrowserProfile>>

// ===== BROWSER COMMANDS =====
#[tauri::command] launch_browser(profile_id: String) -> Result<LaunchResult>
#[tauri::command] close_browser(profile_id: String) -> Result<()>
#[tauri::command] close_all_browsers() -> Result<u32>               // returns count closed
#[tauri::command] get_browser_status(profile_id: String) -> Result<BrowserStatus>
#[tauri::command] get_cdp_url(profile_id: String) -> Result<String>

// ===== FINGERPRINT COMMANDS =====
#[tauri::command] generate_fingerprint(preset: FingerprintPreset) -> Result<BrowserFingerprint>
#[tauri::command] validate_fingerprint(fp: BrowserFingerprint) -> Result<ValidationReport>

// ===== PROXY COMMANDS =====
#[tauri::command] add_proxy(config: ProxyConfig) -> Result<ProxyConfig>
#[tauri::command] list_proxies(filter: ProxyFilter) -> Result<Vec<ProxyConfig>>
#[tauri::command] update_proxy(id: String, update: ProxyConfig) -> Result<ProxyConfig>
#[tauri::command] delete_proxy(id: String) -> Result<()>
#[tauri::command] check_proxy(id: String) -> Result<ProxyCheckResult>
#[tauri::command] batch_check_proxies(ids: Vec<String>) -> Result<Vec<ProxyCheckResult>>
#[tauri::command] import_proxies(text: String, format: String) -> Result<Vec<ProxyConfig>>

// ===== COOKIE COMMANDS =====
#[tauri::command] import_cookies(profile_id: String, data: String, format: CookieFormat) -> Result<u32>
#[tauri::command] export_cookies(profile_id: String, format: CookieFormat) -> Result<String>
#[tauri::command] clear_cookies(profile_id: String) -> Result<()>

// ===== GROUP & TAG COMMANDS =====
#[tauri::command] create_group(name: String, color: String) -> Result<Group>
#[tauri::command] list_groups() -> Result<Vec<Group>>
#[tauri::command] update_group(id: String, name: String, color: String) -> Result<Group>
#[tauri::command] delete_group(id: String) -> Result<()>
#[tauri::command] create_tag(name: String, color: String) -> Result<Tag>
#[tauri::command] list_tags() -> Result<Vec<Tag>>
#[tauri::command] delete_tag(id: String) -> Result<()>

// ===== EXTENSION COMMANDS =====
#[tauri::command] install_extension(crx_path: String, is_global: bool) -> Result<Extension>
#[tauri::command] list_extensions() -> Result<Vec<Extension>>
#[tauri::command] remove_extension(id: String) -> Result<()>
#[tauri::command] toggle_extension(id: String, enabled: bool) -> Result<()>

// ===== SETTINGS COMMANDS =====
#[tauri::command] get_settings() -> Result<AppSettings>
#[tauri::command] update_settings(settings: AppSettings) -> Result<()>
#[tauri::command] get_chromium_info() -> Result<ChromiumInfo>
#[tauri::command] download_chromium() -> Result<()>                 // emits progress events
#[tauri::command] set_chromium_path(path: String) -> Result<ChromiumInfo>

// ===== AUTH COMMANDS =====
#[tauri::command] login(email: String, password: String) -> Result<AuthResponse>
#[tauri::command] register(name: String, email: String, password: String) -> Result<AuthResponse>
#[tauri::command] logout() -> Result<()>
#[tauri::command] get_current_user() -> Result<User>
#[tauri::command] refresh_license() -> Result<User>

// ===== SYSTEM COMMANDS =====
#[tauri::command] get_system_resources() -> Result<SystemResources>
#[tauri::command] get_app_version() -> Result<String>
#[tauri::command] check_for_updates() -> Result<UpdateInfo>
#[tauri::command] export_all_data(path: String) -> Result<String>
#[tauri::command] import_all_data(path: String) -> Result<()>
#[tauri::command] get_error_logs(limit: u32) -> Result<Vec<ErrorLog>>

// Total: ~55 commands
```

## 5.6 Proxy Import Formats

```
Supported Text Formats for Bulk Import:

Format 1 (Basic):
  host:port
  Example: 1.2.3.4:8080

Format 2 (With Auth):
  host:port:username:password
  Example: 1.2.3.4:8080:user1:pass123

Format 3 (With Type):
  type://host:port
  Example: socks5://1.2.3.4:1080

Format 4 (Full):
  type://username:password@host:port
  Example: socks5://user1:pass123@1.2.3.4:1080

Format 5 (CSV):
  type,host,port,username,password,country,name
  Example: socks5,1.2.3.4,1080,user1,pass123,US,MyProxy

Auto-detection:
  Parser tries formats 4 -> 3 -> 2 -> 1 -> CSV in order
  Falls back to Format 1 if ambiguous

Batch Import Limits:
  Free:   max 10 proxies per import
  Starter: max 50
  Pro:     max 500
  Enterprise: max 2000
```

## 5.7 API Error Response Format

```json
// Standard Error Response
{
  "error": {
    "code": "PROFILE_NOT_FOUND",
    "message": "Profile with id 'abc-123' not found",
    "status": 404,
    "details": {}
  }
}

// Error Codes:
// Auth
AUTH_INVALID_CREDENTIALS       401  Invalid email or password
AUTH_TOKEN_EXPIRED             401  JWT token has expired
AUTH_UNAUTHORIZED              403  Not authorized for this action
AUTH_DEVICE_LIMIT              403  Maximum devices reached (3)

// Profile
PROFILE_NOT_FOUND              404  Profile does not exist
PROFILE_ALREADY_RUNNING        409  Browser already running
PROFILE_LOCKED                 423  Profile is locked by another user
PROFILE_LIMIT_REACHED          403  Plan profile limit exceeded
PROFILE_LAUNCH_FAILED          500  Failed to launch browser
PROFILE_DATA_CORRUPT           500  Profile data is corrupted

// Proxy
PROXY_NOT_FOUND                404  Proxy does not exist
PROXY_CHECK_FAILED             502  Proxy connectivity check failed
PROXY_CHECK_TIMEOUT            504  Proxy check timed out (>5s)
PROXY_IMPORT_PARSE_ERROR       400  Could not parse proxy text

// Browser
BROWSER_CHROMIUM_NOT_FOUND     404  Chromium not installed
BROWSER_CHROMIUM_OUTDATED      426  Chromium version too old
BROWSER_LAUNCH_TIMEOUT         504  Browser did not start in time
BROWSER_CRASH                  500  Browser process crashed

// System
SYSTEM_DISK_FULL               507  Insufficient disk space (<500MB)
SYSTEM_MEMORY_LOW              507  RAM usage above 90%
SYSTEM_DB_ERROR                500  Database operation failed

// Validation
VALIDATION_INVALID_INPUT       400  Request body validation failed
VALIDATION_FINGERPRINT_INVALID 400  Fingerprint consistency error
```

## 5.8 Profile Batch Create & Auto-naming

```
Batch Create Flow:
  1. User clicks "Batch Create" button
  2. Modal opens with configuration:

  +--------------------------------------------------------------+
  |  Batch Create Profiles                                  x    |
  +--------------------------------------------------------------+
  |  Number of Profiles:  [10        ]  (max 100)                |
  |                                                              |
  |  Naming Pattern:      [{group}-{number}              ]       |
  |  Preview:             FB Ads-01, FB Ads-02, FB Ads-03...     |
  |                                                              |
  |  Group:               [Facebook Ads                  v]      |
  |  Tags:                [facebook] [ads] [+ Add Tag     ]      |
  |                                                              |
  |  OS:                  (o) Random  ( ) Windows 10             |
  |                       ( ) Windows 11  ( ) macOS              |
  |  Fingerprint:         [Auto Generate (Random)        v]      |
  |                                                              |
  |  Proxy Assignment:                                           |
  |    (o) No proxy                                              |
  |    ( ) Random from pool                                      |
  |    ( ) Sequential from list (1 proxy = 1 profile)            |
  |                                                              |
  |                    [Cancel]        [Create 10 Profiles]      |
  +--------------------------------------------------------------+

Naming Patterns:
  {name}      -> Custom text prefix
  {group}     -> Group name
  {number}    -> Sequential number (01, 02, 03...)
  {random}    -> Random 4-char string (a1b2)
  {country}   -> Proxy country code (US, UK, SG)
  {os}        -> OS short name (Win10, Mac14)

Examples:
  Pattern: "FB Ads {number}"     -> FB Ads 01, FB Ads 02, ...
  Pattern: "{group}-{number}"    -> Facebook Ads-01, Facebook Ads-02, ...
  Pattern: "Bot-{country}-{random}" -> Bot-US-a1b2, Bot-UK-c3d4, ...

Number Padding:
  1-9 profiles:    1-digit (1, 2, 3)
  10-99 profiles:  2-digit (01, 02, 03)
  100+ profiles:   3-digit (001, 002, 003)
```

## 5.9 Frontend Routes (React Router v6)

```typescript
// src/App.tsx - Route definitions
<Routes>
  {/* Auth (no sidebar) */}
  <Route path="/login" element={<Login />} />
  <Route path="/register" element={<Register />} />
  <Route path="/forgot-password" element={<ForgotPassword />} />

  {/* Main App (with sidebar) */}
  <Route path="/" element={<MainLayout />}>
    <Route index element={<Dashboard />} />
    <Route path="profiles" element={<Profiles />} />
    <Route path="profiles/:id" element={<ProfileDetail />} />
    <Route path="proxy" element={<Proxy />} />
    <Route path="groups" element={<Groups />} />
    <Route path="groups/:id" element={<GroupDetail />} />
    <Route path="trash" element={<Trash />} />
    <Route path="extensions" element={<Extensions />} />
    <Route path="automation" element={<Automation />} />
    <Route path="team" element={<Team />} />
    <Route path="settings" element={<Settings />} />
    <Route path="settings/:tab" element={<Settings />} />
  </Route>

  {/* 404 */}
  <Route path="*" element={<NotFound />} />
</Routes>
```

## 5.10 State Management (Zustand Stores)

```typescript
// === useAuthStore ===
interface AuthStore {
  user: User | null;
  isAuthenticated: boolean;
  isLoading: boolean;
  login: (email: string, password: string) => Promise<void>;
  register: (name: string, email: string, password: string) => Promise<void>;
  logout: () => Promise<void>;
  refreshLicense: () => Promise<void>;
}

// === useProfileStore ===
interface ProfileStore {
  profiles: BrowserProfile[];
  selectedIds: Set<string>;
  filter: ProfileFilter;
  sortBy: 'name' | 'created_at' | 'last_opened_at' | 'status';
  sortOrder: 'asc' | 'desc';
  viewMode: 'grid' | 'table' | 'list';
  isLoading: boolean;

  fetchProfiles: () => Promise<void>;
  createProfile: (config: CreateProfileRequest) => Promise<void>;
  updateProfile: (id: string, update: Partial<BrowserProfile>) => Promise<void>;
  deleteProfile: (id: string) => Promise<void>;
  cloneProfile: (id: string) => Promise<void>;
  launchBrowser: (id: string) => Promise<void>;
  closeBrowser: (id: string) => Promise<void>;
  toggleSelect: (id: string) => void;
  selectAll: () => void;
  deselectAll: () => void;
  setFilter: (filter: ProfileFilter) => void;
  setSort: (sortBy: string, order: string) => void;
  setViewMode: (mode: 'grid' | 'table' | 'list') => void;
}

// === useProxyStore ===
interface ProxyStore {
  proxies: ProxyConfig[];
  isChecking: boolean;
  fetchProxies: () => Promise<void>;
  addProxy: (config: ProxyConfig) => Promise<void>;
  deleteProxy: (id: string) => Promise<void>;
  checkProxy: (id: string) => Promise<void>;
  batchCheckProxies: (ids: string[]) => Promise<void>;
  importProxies: (text: string) => Promise<void>;
}

// === useTeamStore ===
interface TeamStore {
  team: Team | null;
  activityLogs: ActivityLog[];
  fetchTeam: () => Promise<void>;
  createTeam: (name: string) => Promise<void>;
  inviteMember: (email: string, role: string) => Promise<void>;
  removeMember: (userId: string) => Promise<void>;
  fetchActivityLogs: () => Promise<void>;
}

// === useSettingsStore ===
interface SettingsStore {
  settings: AppSettings;
  chromiumInfo: ChromiumInfo | null;
  fetchSettings: () => Promise<void>;
  updateSettings: (settings: Partial<AppSettings>) => Promise<void>;
  downloadChromium: () => Promise<void>;
  setChromiumPath: (path: string) => Promise<void>;
}

// === useUIStore ===
interface UIStore {
  sidebarExpanded: boolean;
  activeModal: string | null;
  toasts: NotificationPayload[];
  theme: 'dark' | 'light' | 'system';
  toggleSidebar: () => void;
  openModal: (name: string) => void;
  closeModal: () => void;
  addToast: (toast: NotificationPayload) => void;
  removeToast: (id: string) => void;
}
```

## 5.11 Database Migration Strategy

```
Migration System: Sequential numbered SQL files
Location: src-tauri/migrations/

Naming Convention:
  001_initial.sql              -- Base schema (all tables)
  002_add_devices.sql          -- Add devices table
  003_add_sync_queue.sql       -- Add sync_queue + error_logs
  004_add_proxy_groups.sql     -- Add proxy_groups table
  ...

Migration Process:
  1. On app startup, check current schema version
  2. Compare with available migration files
  3. Run pending migrations in order, wrapped in transaction
  4. Update schema_version in settings table
  5. If migration fails:
     a. Rollback transaction
     b. Show error to user
     c. Offer to restore from backup
     d. Log error with full context

Pre-migration Safety:
  - Auto-backup database before any migration
  - Backup file: {app_data}/backups/db/pre_migration_{version}_{timestamp}.db
  - Keep last 3 pre-migration backups

Development Workflow:
  - New migration = new SQL file with next number
  - Never modify existing migration files
  - Down migrations not supported (use new migration to revert)
  - Test migrations on copy of production data before release
```

---

# 6. CHROMIUM ENGINE MANAGEMENT

## 6.1 Supported Versions

| Parameter              | Value                                     |
|:-----------------------|:------------------------------------------|
| Minimum Chromium       | v120                                      |
| Recommended Chromium   | Latest stable (auto-updated)             |
| Maximum Chromium       | No limit (forward compatible)            |
| Fallback               | System-installed Chrome/Chromium         |

## 6.2 Chromium Download & Storage

```
First Launch Flow:
  1. App checks for Chromium at configured path
  2. If not found, show "Chromium Setup" dialog
  3. User can:
     a) Auto-download (recommended) - downloads from official CDN
     b) Point to existing Chrome/Chromium installation
     c) Skip (limited functionality warning)
  4. Download progress shown with estimated time
  5. Verify integrity (SHA-256 checksum)
  6. Extract to default path

Default Storage Paths:
  Windows: %LOCALAPPDATA%\Cloneind\chromium\
  macOS:   ~/Library/Application Support/Cloneind/chromium/

Download Source:
  Primary:   https://storage.googleapis.com/chromium-browser-snapshots/
  Secondary: https://cdn.cloneind.com/chromium/ (mirror)

Download Size: ~150-200 MB compressed, ~500-600 MB extracted
```

## 6.3 Auto-Update Chromium

```
Update Check Flow:
  1. On app startup, check installed Chromium version
  2. Compare with latest stable from update server
  3. If update available:
     a) Show non-blocking notification
     b) Download in background
     c) Apply on next browser launch (no running profiles)
  4. Keep previous version as fallback
  5. Auto-cleanup old versions after 7 days

Update Frequency: Every 7 days
Max stored versions: 2 (current + previous)
```

---

# 7. CLOUD SYNC ARCHITECTURE

## 7.1 Sync Scope

| Data Type              | Synced? | Method                    | Notes                          |
|:-----------------------|:--------|:--------------------------|:-------------------------------|
| Profile metadata       | Yes     | Supabase Realtime DB      | Name, tags, groups, config     |
| Fingerprint config     | Yes     | Supabase Realtime DB      | All fingerprint parameters     |
| Proxy list             | Yes     | Supabase Realtime DB      | Encrypted passwords            |
| Groups & Tags          | Yes     | Supabase Realtime DB      | Structure only                 |
| App settings           | Yes     | Supabase Realtime DB      | Theme, language, preferences   |
| Cookies                | Yes     | Cloudflare R2 (encrypted) | Encrypted at rest              |
| user-data-dir          | No      | -                         | Too large, stays local only    |
| Extensions (CRX files) | No      | -                         | Re-download on new device      |
| Activity logs          | Yes     | Supabase DB               | Team activity only             |

## 7.2 Sync Mechanism

```
Sync Strategy: Incremental with Version Vectors

1. Each entity has a sync_version counter
2. On local change: increment sync_version, add to sync_queue
3. Background sync processor:
   a. Process queue every 30 seconds (or on-demand)
   b. Send changes to Supabase
   c. Receive remote changes via Realtime subscription
   d. Apply remote changes to local SQLite

Conflict Resolution: Last-Write-Wins (LWW)
  - Each change carries timestamp + device_id
  - Most recent timestamp wins
  - Conflicts logged for user review (optional)

Bandwidth Estimation:
  - Initial sync (100 profiles): ~2-5 MB
  - Incremental sync: ~1-10 KB per change
  - Cookie sync: ~50-200 KB per profile
```

## 7.3 Sync States

```
Profile Sync States:
  [local_only]  --> New profile, not yet synced
  [syncing]     --> Currently uploading/downloading
  [synced]      --> In sync with cloud
  [conflict]    --> Local and remote differ (needs resolution)
  [error]       --> Sync failed (will retry)
```

---

# 8. ERROR HANDLING & RECOVERY

## 8.1 Browser Process Errors

| Error Scenario                        | Detection Method                   | Recovery Action                              |
|:--------------------------------------|:-----------------------------------|:---------------------------------------------|
| Browser crash during use              | PID heartbeat check (every 5s)     | Set status to 'error', notify user, offer relaunch |
| Browser fails to launch               | Process exit code check             | Show error with debug info, suggest fixes    |
| Orphaned PID (process died silently)  | Periodic PID validation             | Auto-cleanup status, reset to 'idle'         |
| Profile stuck in 'running' on app start| Startup PID validation             | Validate all PIDs, reset dead ones to 'idle' |
| Chrome user-data-dir locked            | File lock check before launch       | Wait 3s, retry, then offer force-unlock      |
| Proxy connection failed               | Browser network error via CDP       | Notify user, offer proxy switch              |
| Out of disk space                      | Pre-launch disk check               | Warn user before launch if <500MB free       |

## 8.2 Database Errors

```
Database Recovery Strategy:
  1. SQLite WAL mode enabled (Write-Ahead Logging)
  2. Auto-backup before migrations
  3. If database corrupt:
     a. Attempt PRAGMA integrity_check
     b. Try to recover from WAL file
     c. Restore from last auto-backup
     d. Last resort: rebuild from cloud sync data
  4. Auto-backup schedule: daily (keep last 7 backups)
  5. Backup location: {app_data}/backups/db/

Database Backup Files:
  cloneind_backup_2025-01-01.db
  cloneind_backup_2025-01-02.db
  ... (max 7 files, oldest auto-deleted)
```

## 8.3 Network Errors

| Scenario                    | Behavior                                          |
|:----------------------------|:--------------------------------------------------|
| Internet disconnected       | Switch to offline mode, queue sync changes        |
| Cloud sync server down      | Retry with exponential backoff (5s, 15s, 60s, 5m) |
| License server unreachable  | Use cached license, grace period 7 days           |
| Proxy checker timeout        | Mark proxy as 'unchecked', retry once             |
| Chromium download interrupted| Resume from last byte (HTTP Range header)         |

## 8.4 Resource Limiter

```
Automatic Resource Protection:
  - Max concurrent browsers: dynamically calculated
    Formula: (available_ram_mb - 2048) / 150
    Example: 16GB RAM = (16384 - 2048) / 150 = ~95 max browsers
  - Warning at 80% RAM usage
  - Block new launches at 90% RAM usage
  - CPU throttling warning at 90% CPU for >30 seconds
```

---

# 9. OFFLINE MODE BEHAVIOR

## 9.1 Feature Availability

| Feature                | Offline? | Notes                                     |
|:-----------------------|:---------|:------------------------------------------|
| Launch browser profile | Yes      | Core functionality, always available      |
| Create/edit profile    | Yes      | Saved locally, synced when online         |
| Fingerprint generation | Yes      | All generation is local                   |
| Proxy management       | Yes      | Add/edit proxies (checker needs internet) |
| Cookie import/export   | Yes      | Fully local operation                     |
| Extension management   | Yes      | Local CRX files                           |
| Proxy checker          | No       | Requires internet connection              |
| Cloud sync             | No       | Queued, synced when online                |
| License validation     | Cached   | Grace period: 7 days from last check      |
| Team collaboration     | No       | Requires server connection                |
| App updates            | No       | Check when online                         |
| Crash reporting        | Queued   | Sent when online                          |

## 9.2 License Offline Grace

```
License Validation Flow:
  1. On app startup, check last_license_check timestamp
  2. If online: validate with server, update timestamp
  3. If offline:
     a. If last check < 7 days ago: allow full access
     b. If last check 7-14 days ago: show warning banner
     c. If last check > 14 days ago: downgrade to Free tier
     d. Upon reconnection: re-validate immediately
```

---

# 10. LOGGING & MONITORING

## 10.1 Application Logging

```
Log Configuration:
  Location (Windows): %LOCALAPPDATA%\Cloneind\logs\
  Location (macOS):   ~/Library/Logs/Cloneind/
  Format: JSON lines (structured logging)
  Rotation: Max 10 MB per file, keep last 7 days
  Levels: error > warn > info > debug > trace

Log Files:
  cloneind.log           # Main application log
  browser.log            # Browser launch/close events
  sync.log               # Cloud sync operations
  api.log                # Local REST API requests

Log Entry Format:
  {
    "timestamp": "2025-01-01T12:00:00.000Z",
    "level": "info",
    "source": "browser::launcher",
    "message": "Profile launched successfully",
    "context": {
      "profile_id": "abc-123",
      "pid": 12345,
      "launch_time_ms": 2100
    }
  }
```

## 10.2 Crash Reporting

```
Provider: Sentry (opt-in, disabled by default)
Data collected (when opted-in):
  - Error message and stack trace
  - OS version and architecture
  - App version
  - Anonymous device ID (not tied to user account)
  - Chromium version
  - Number of profiles (count only)

Data NOT collected:
  - Profile names or content
  - Proxy credentials
  - Cookies
  - User email or personal info
  - Browsing history
```

## 10.3 Anonymous Usage Analytics

```
Provider: PostHog (self-hosted) or local-only aggregation
Opt-in: User must explicitly enable in Settings
Metrics collected (when opted-in):
  - App open/close events
  - Feature usage counts (profile created, browser launched, etc.)
  - Performance metrics (launch time, memory usage)
  - Error counts (no details)

User can:
  - View all collected data in Settings
  - Export their data
  - Delete all data
  - Opt-out at any time
```

---

# 11. PRICING & BUSINESS MODEL

## 11.1 Pricing Tiers

| Feature              | FREE     | STARTER    | PRO        | ENTERPRISE |
|:---------------------|:---------|:-----------|:-----------|:-----------|
| **Price**            | $0/mo    | $12/mo     | $39/mo     | $99/mo     |
| **Profiles**         | 10       | 50         | 200        | Unlimited  |
| **Team members**     | -        | 2          | 5          | 20         |
| **Cloud sync**       | -        | Yes        | Yes        | Yes + backup|
| **Fingerprint**      | Basic    | Advanced   | Advanced   | Advanced   |
| **API access**       | -        | -          | REST API   | REST API   |
| **Support**          | Community| Email      | Priority   | Dedicated  |
| **Community**        | Public   | Public     | Private Discord | Private + 1-on-1 |

Annual billing: 20% discount
Lifetime deal: 5x monthly price (one-time payment)

Examples:
  - Starter Annual: $12 x 12 x 0.8 = $115.20/year
  - Pro Annual: $39 x 12 x 0.8 = $374.40/year
  - Pro Lifetime: $39 x 5 = $195 (one-time)

Payment Providers:
  - Primary: Stripe (international)
  - Secondary: Paddle (for tax compliance)
  - Regional: Xendit (Indonesia/SEA)

---

# 12. DEVELOPMENT ROADMAP

## Phase 1: MVP (Month 1-3) -- "Walk"

- Setup Tauri + React + TypeScript project
- SQLite database setup + migrations
- Basic UI layout (sidebar, header, main content)
- Profile CRUD (create, read, update, delete)
- Basic fingerprint generation (UA, screen, timezone, canvas, WebGL)
- Chromium detection and path configuration
- Chrome launcher with user-data-dir isolation
- Basic proxy support (HTTP/SOCKS5)
- Fingerprint extension (Manifest V3, core spoofing)
- Cookie import/export (JSON format)
- Dark/Light theme
- Process monitor (PID tracking, status management)
- Error handling for browser launch failures
- Basic logging system
- Profile search and sort
- Profile tags and groups
- Settings page (Chromium path, storage path, theme)

## Phase 2: Growth (Month 4-6) -- "Run"

- User registration & login (Supabase Auth)
- License/plan management
- Cloud profile sync (basic)
- Device binding
- Payment integration (Stripe/Paddle)
- Team creation & invitation
- Role-based access control (Owner/Admin/Member/Viewer)
- Profile sharing
- Activity logs
- Concurrent profile lock
- Team proxy pool
- Extension management (CRX install)
- Batch operations (launch, close, delete, create)
- Cookie editor (view/edit individual cookies)
- Advanced proxy features (rotation, groups, geo-detection)
- Multiple cookie formats (Netscape, Base64, EditThisCookie)
- Chromium auto-download & auto-update
- Profile export/import (.cloneind format)
- Internationalization (English + Bahasa Indonesia)
- Crash reporting (Sentry, opt-in)
- Quick Create (1-click profile generation)

## Phase 3: Scale (Month 7-12) -- "Fly"

- Local REST API with JWT auth
- Selenium/Puppeteer/Playwright integration
- CDP WebSocket endpoint per profile
- Webhook notifications
- API documentation
- Font fingerprint spoofing (custom font lists)
- ClientRects noise injection
- Speech synthesis spoofing
- Battery API spoofing
- Improved WebGL vendor/renderer database
- Mobile device emulation
- Fingerprint consistency validator
- SSO (SAML/OIDC) login
- Admin dashboard (web)
- Usage analytics (opt-in)
- Bulk license management
- Self-hosted option
- Plugin system (3rd party extensions)
- Import from competitors (GoLogin, AdsPower)
- Offline mode with grace period
- Advanced backup & restore

---

# 13. PERFORMANCE TARGETS

| Metric                    | Target                         | Measurement                        |
|:--------------------------|:-------------------------------|:-----------------------------------|
| App startup time          | < 1.5 seconds                  | Cold start to interactive          |
| Installer size (Windows)  | < 15 MB                        | NSIS installer                     |
| Installer size (macOS)    | < 12 MB                        | DMG file                           |
| App RAM usage (idle)      | < 80 MB                        | No browsers running                |
| Per-browser RAM overhead  | < 30 MB                        | Cloneind overhead only             |
| Profile launch time       | < 3 seconds                    | Click to browser visible           |
| Max concurrent profiles   | 50+ on 16GB RAM                | With basic pages loaded            |
| SQLite query time         | < 50ms                         | For 10,000 profiles                |
| Profile search            | < 100ms                        | Full-text search                   |
| Proxy check               | < 5 seconds                    | Per proxy, timeout included        |
| Cloud sync (incremental)  | < 2 seconds                    | Single profile change              |
| Cloud sync (initial)      | < 30 seconds                   | 100 profiles, first sync           |
| Chromium download          | < 5 minutes                    | On 10 Mbps connection              |

---

# 14. SECURITY REQUIREMENTS

| ID     | Requirement              | Implementation                                      |
|:-------|:-------------------------|:-----------------------------------------------------|
| SEC-01 | Encrypt proxy passwords  | AES-256-GCM, key derived from master password        |
| SEC-02 | Encrypt cookie data      | AES-256-GCM at rest in SQLite                        |
| SEC-03 | Secure IPC               | Tauri command allowlist (no wildcard)                |
| SEC-04 | No eval()                | CSP: no inline scripts, no eval                      |
| SEC-05 | Profile isolation        | Each profile has separate user-data-dir              |
| SEC-06 | Secure auto-update       | Signed update packages (Tauri built-in)              |
| SEC-07 | API auth                 | JWT tokens with 24h expiry for local API             |
| SEC-08 | Team data isolation      | Server-side validation of team membership            |
| SEC-09 | Input sanitization       | All user inputs sanitized before DB/process          |
| SEC-10 | Dependency audit         | Weekly npm audit + cargo audit                       |
| SEC-11 | Secure cloud sync        | TLS 1.3 for all cloud communication                 |
| SEC-12 | Master password          | Optional master password for sensitive data          |
| SEC-13 | Extension sandboxing     | Fingerprint extension runs in isolated context       |
| SEC-14 | Anti-tampering           | Binary integrity check on startup                    |

---

# 15. TESTING STRATEGY

## 15.1 Testing Pyramid

```
+---------------------------------------------+
|              TESTING PYRAMID                |
|                                             |
|                  /\                          |
|                 /  \     E2E Tests          |
|                / 5% \    (Playwright)       |
|               /------\                      |
|              /        \                     |
|             / 20%      \  Integration Tests |
|            /  Tauri IPC  \                  |
|           /--------------\                  |
|          /                \                 |
|         /     75%          \ Unit Tests     |
|        /  TS: Vitest        \ (Vitest +    |
|       /   Rust: cargo test   \  cargo test)|
|      /------------------------\            |
+---------------------------------------------+
```

## 15.2 Unit Tests

```
Frontend (Vitest):
  - Fingerprint generation functions
  - Cookie parser (all formats)
  - Data validators
  - Store actions (Zustand)
  - Utility functions

Backend (cargo test):
  - Database operations (CRUD)
  - Encryption/decryption
  - Chrome flag generation
  - Fingerprint validator
  - Proxy checker logic
  - User agent parser
```

## 15.3 Integration Tests

```
Tauri IPC Tests:
  - Profile create -> launch -> close flow
  - Proxy import -> assign -> check flow
  - Cookie import -> apply -> export flow
  - Settings change -> apply -> persist flow
  - Team invite -> join -> access flow
```

## 15.4 E2E Tests (Playwright)

```
Critical User Flows:
  1. Login -> Create Profile -> Launch Browser -> Close
  2. Import Proxies -> Check -> Assign to Profile
  3. Import Cookies -> Launch -> Verify cookies applied
  4. Create Team -> Invite -> Share Profile
  5. Export Profile -> Delete -> Import -> Verify
```

## 15.5 Fingerprint Validation Testing

Every release must pass these external tests:
- https://browserleaks.com (Canvas, WebGL, Audio, Fonts)
- https://pixelscan.net (Overall score)
- https://creepjs.com (Advanced fingerprint)
- https://whoer.net (IP/DNS leak)
- https://iphey.com (Anti-detect detection)
- https://bot.sannysoft.com (Automation detection)

Acceptance Criteria:
- browserleaks.com: All fingerprint values match configured profile
- pixelscan.net: Score > 90%
- creepjs.com: No "lied" indicators
- whoer.net: 100% anonymity score (with proxy)
- iphey.com: "Trusted" status
- bot.sannysoft.com: No bot detection flags

---

# 16. CI/CD & DEVOPS PIPELINE

## 16.1 CI Pipeline (GitHub Actions)

```
Trigger: Every push to main, every PR

Jobs:
  1. lint-frontend:
     - eslint + prettier check
     - TypeScript type check (tsc --noEmit)

  2. lint-backend:
     - cargo clippy
     - cargo fmt -- --check

  3. test-frontend:
     - vitest run --coverage
     - Coverage threshold: 70%

  4. test-backend:
     - cargo test
     - Coverage threshold: 70%

  5. build-check:
     - npm run build (frontend)
     - cargo build (backend)
     - Verify no warnings

  6. security-audit:
     - npm audit --audit-level=high
     - cargo audit
```

## 16.2 Release Pipeline

```
Trigger: Git tag v*.*.* push

Jobs:
  1. Build Windows:
     - Build Tauri app (NSIS installer)
     - Code sign (Windows Authenticode)
     - Upload to GitHub Releases

  2. Build macOS:
     - Build Tauri app (DMG)
     - Code sign (Apple Developer ID)
     - Notarize with Apple
     - Upload to GitHub Releases

  3. Update Server:
     - Upload update manifest to CDN
     - Update latest version in API

  4. Notify:
     - Post changelog to Discord
     - Send email to beta testers
```

## 16.3 Release Channels

| Channel | Audience        | Update Frequency | Auto-Update |
|:--------|:----------------|:-----------------|:------------|
| Stable  | All users       | Monthly          | Yes         |
| Beta    | Opt-in testers  | Weekly           | Yes         |
| Dev     | Internal team   | Daily            | Manual      |

---

# 17. LEGAL & COMPLIANCE

## 17.1 Terms of Service

Key points to include:
- Acceptable use policy (no illegal activities)
- Account responsibility
- Service level agreement (SLA) for paid plans
- Termination conditions
- Limitation of liability
- Dispute resolution

## 17.2 Privacy Policy

GDPR & data privacy requirements:
- What data is collected and why
- Data retention periods:
  - Account data: retained while account active + 30 days
  - Activity logs: 90 days
  - Error/crash reports: 30 days
  - Usage analytics: 365 days (anonymized)
- User rights: access, export, delete, portability
- Third-party data processors: Supabase, Stripe, Sentry
- Cookie policy (for the app itself)
- Data breach notification: within 72 hours

## 17.3 Open Source Compliance

| Component       | License    | Compliance Action                  |
|:----------------|:-----------|:-----------------------------------|
| Chromium        | BSD 3      | Include license in distribution    |
| Tauri           | MIT/Apache | Include license in distribution    |
| React           | MIT        | Include license in distribution    |
| SQLite          | Public Dom | No action required                 |
| Shadcn/UI       | MIT        | Include license in distribution    |
| TailwindCSS     | MIT        | Include license in distribution    |

All third-party licenses must be bundled in the application under
Help > Open Source Licenses

## 17.4 Data Export & Portability

Users must be able to:
- Export all their data (profiles, proxies, settings) in open format (JSON/ZIP)
- Delete their account and all associated cloud data
- Transfer data between Cloneind instances

---

# 18. SUCCESS METRICS (KPIs)

## Phase 1 (Month 3)

| KPI                        | Target  |
|:---------------------------|:--------|
| Beta users                 | 500+    |
| Daily active users         | 100+    |
| Crash rate                 | < 1%    |
| App rating (if published)  | > 4.0/5 |
| Browser launch success rate| > 99%   |
| Fingerprint pass rate      | > 95%   |

## Phase 2 (Month 6)

| KPI                        | Target              |
|:---------------------------|:--------------------|
| Registered users           | 5,000+              |
| Paying customers           | 200+ (4% conversion)|
| MRR (Monthly Recurring Rev)| $3,000+             |
| Churn rate                 | < 10%/month         |
| NPS Score                  | > 40                |
| Cloud sync uptime          | > 99.5%             |

## Phase 3 (Month 12)

| KPI                        | Target   |
|:---------------------------|:---------|
| Registered users           | 25,000+  |
| Paying customers           | 1,500+   |
| MRR                        | $25,000+ |
| Team accounts              | 100+     |
| API users                  | 200+     |
| Customer support response  | < 24h    |

---

## APPENDIX

### A. Glossary

| Term            | Definition                                                       |
|:----------------|:-----------------------------------------------------------------|
| Anti-detect     | Teknologi agar tiap profil browser muncul sebagai device unik    |
| Fingerprint     | Kumpulan atribut browser/device untuk identifikasi               |
| CDP             | Chrome DevTools Protocol - API untuk kontrol Chrome              |
| user-data-dir   | Direktori profil Chrome berisi data sesi                         |
| WebRTC          | Dapat membocorkan IP asli                                        |
| Canvas FP       | Teknik fingerprint via HTML5 Canvas                              |
| WebGL FP        | Teknik fingerprint via WebGL                                     |
| Noise injection | Menambahkan noise acak untuk menghindari pencocokan fingerprint  |
| CRX             | Format file Chrome Extension                                     |
| IPC             | Inter-Process Communication (Tauri frontend - backend)           |
| MV3             | Manifest V3 - format terbaru Chrome Extension                    |
| LWW             | Last-Write-Wins - strategi resolusi konflik sync                 |
| WAL             | Write-Ahead Logging - mode SQLite untuk reliability              |

### B. References

- Tauri Documentation: https://tauri.app/v1/guides/
- Chrome Command Line Switches: https://peter.sh/experiments/chromium-command-line-switches/
- Chrome DevTools Protocol: https://chromedevtools.github.io/devtools-protocol/
- BrowserLeaks Test Suite: https://browserleaks.com/
- Fingerprint.js Documentation: https://fingerprint.com/blog/browser-fingerprinting-techniques/
- Chrome Extension Manifest V3: https://developer.chrome.com/docs/extensions/mv3/intro/
- Supabase Documentation: https://supabase.com/docs
- Tauri Auto-Update: https://tauri.app/v1/guides/distribution/updater/
- GDPR Compliance: https://gdpr.eu/checklist/

---
Document Version: 2.0
Last Updated: 2026-03-14
Author: Cloneind Product Team
Status: Approved for Development

Langkah selanjutnya: setup project Tauri + React + TypeScript dan mulai implementasi sesuai Phase 1 Roadmap.
