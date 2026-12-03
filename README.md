# PulseBoard

**PulseBoard** is a full-stack remote engineering job application tracker built with **Laravel-Rust**, **Inertia.js**, **Svelte 5**, **Tailwind CSS v4**, and **SQLite**—packaged into a self-contained Rust release binary with compile-time embedded frontend assets and asynchronous background follow-up reminders.

---

## Demo

<!-- Record with SimpleScreenRecorder + ffmpeg and drag-and-drop the MP4 directly into your GitHub README editor (or replace with a hosted video/GIF link) -->
> 🎥 **Walkthrough Video:** *[Upload your `SimpleScreenRecorder` + `ffmpeg` demo MP4 here to showcase live CRUD, stage filtering, SQLite background queue execution, and single-binary serving]*

---

## Key Features

- **Full-Stack Pipeline Tracking:** Log applications with company, role, tech stack, and optional job posting URLs, and transition entries across `Applied`, `Interview`, `Offer`, and `Rejected` stages.
- **Type-Safe Request Validation:** Server-side input validation enforced via `#[laravel::input]` with automatic Inertia form error hydration in Svelte 5.
- **Automated Background Follow-Ups (`laravel::queue`):** Logging a new application dispatches a delayed `ScheduleFollowUp` job (7-day cadence) to SQLite. If the application remains in `applied` status when the worker processes the job, PulseBoard automatically flags `follow_up_due` and surfaces a filterable **Follow-up Due** badge.
- **Reactive Svelte 5 UI:** Built with Svelte 5 runes (`$state`, `$derived`, `$props`) and Inertia.js partial reloads (`preserveScroll`) for instant filtering and stage updates without full-page refreshes.
- **Single-Binary Release Build (`laravel::embed!`):** Production Vite bundles (`public/build/`) are baked directly into the compiled `target/release/pulseboard` binary at compile time with `Content-Type` and immutable `Cache-Control` headers—requiring zero Node.js or Vite processes in production.

---

## Architecture Overview

```text
┌──────────────────────────────────────────────────────────────────────┐
│                     pulseboard (Rust Binary)                         │
│                                                                      │
│  ┌─────────────────────┐   ┌──────────────────────────────────────┐  │
│  │  HTTP & Inertia     │   │  Embedded Static Assets              │  │
│  │  Handlers (Axum)    │   │  laravel::embed!("public/build")     │  │
│  │  • GET  /           │   │  • Hashed Svelte 5 JS bundles        │  │
│  │  • POST /applications│  │  • Compiled Tailwind CSS v4          │  │
│  │  • PATCH /.../{id}  │   └──────────────────────────────────────┘  │
│  │  • DELETE /.../{id} │                                             │
│  └──────────┬──────────┘   ┌──────────────────────────────────────┐  │
│             │              │  Background Queue Worker             │  │
│             ▼              │  `queue:work`                        │  │
│  ┌─────────────────────┐   │  • Polls SQLite `jobs` table         │  │
│  │  SQLite Database    │◄──┤  • Executes `ScheduleFollowUp`       │  │
│  │  database.sqlite    │   │  • Sets `follow_up_due = 1`          │  │
│  └─────────────────────┘   └──────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────────────┘
```

### Project Structure

```text
pulseboard/
├── database/
│   ├── migrations/              # Schema & queue table migrations
│   └── database.sqlite          # SQLite database & queue storage
├── resources/
│   ├── css/app.css              # Tailwind CSS v4 entry
│   ├── js/
│   │   ├── app.ts               # Inertia + Svelte 5 client bootstrap
│   │   └── Pages/Dashboard.svelte
│   └── views/app.html           # Root Inertia HTML shell
├── src/
│   ├── handlers/mod.rs          # Validated HTTP & Inertia controllers
│   ├── jobs/                    # Queueable background jobs (`ScheduleFollowUp`)
│   ├── models/                  # `JobApplication` ORM model
│   └── main.rs                  # Router, middleware, migrations & embedded asset server
├── build.rs                     # Cargo rebuild triggers for migrations, views & build assets
├── package.json                 # pnpm scripts (`dev`, `build`, `release`)
└── vite.config.ts               # Vite + Laravel + Svelte 5 + Tailwind v4 config
```

---

## Tech Stack

| Layer | Technology |
| :--- | :--- |
| **Backend Framework** | Rust (`laravel-rust` 0.1.5 — Axum, Tokio, Typed Validation, Migrations, Queue) |
| **Frontend & Bridge** | Svelte 5 (Runes), TypeScript, Inertia.js (`@inertiajs/svelte`) |
| **Styling** | Tailwind CSS v4 (`@tailwindcss/vite`) |
| **Database & Queue** | SQLite (`DATABASE_URL=sqlite://database/database.sqlite`, `QUEUE_CONNECTION=database`) |
| **Tooling & Packaging** | `pnpm`, Vite, `laravel::embed!` compile-time asset embedding |

---

## Getting Started

### Prerequisites

- **Rust** (stable toolchain via `rustup`)
- **Node.js** & **pnpm**
- **SQLite 3**

### 1. Clone & Configure Environment

```bash
git clone https://github.com/ShivamGitD/PulseBoard.git
cd PulseBoard

cp .env.example .env
mkdir -p database && touch database/database.sqlite
```

Ensure `.env` includes:

```env
APP_NAME=PulseBoard
APP_ENV=local
APP_DEBUG=true
APP_URL=http://127.0.0.1:8000

DB_CONNECTION=sqlite
DATABASE_URL=sqlite://database/database.sqlite

QUEUE_CONNECTION=database
```

### 2. Install Frontend Dependencies & Run Migrations

```bash
pnpm install
cargo run -- migrate
```

### 3. Run in Development Mode

Start the Rust web server, Vite dev server, and background queue worker in separate terminal panes:

```bash
# Terminal 1: Rust backend (http://127.0.0.1:8000)
cargo run

# Terminal 2: Vite + Svelte 5 HMR server
pnpm dev

# Terminal 3: SQLite background queue worker
cargo run -- queue:work
```

---

## Production Single-Binary Build

To compile the minified Svelte 5 + Tailwind CSS bundle and embed it directly inside an optimized Rust release binary (no Vite dev server required at runtime):

```bash
pnpm release
```

This runs `vite build && cargo build --release`. Once compiled, run the standalone server and worker directly from `./target/release/pulseboard`:

```bash
# Start production web server
./target/release/pulseboard

# Start production queue worker
./target/release/pulseboard queue:work
```

---

## Author

**Shivam Dixit**
- GitHub: [@ShivamGitD](https://github.com/ShivamGitD)
- Portfolio: [portfolio.shivam-dixit-github.workers.dev](https://portfolio.shivam-dixit-github.workers.dev)