# electron-leptos-wasm

A desktop application built with **Electron**, **Leptos** (Rust), and **WebAssembly**. The frontend UI is written in Rust using the Leptos framework, compiled to WASM, and rendered inside an Electron shell — replacing the traditional HTML/JS renderer with high-performance Rust logic.

## Architecture

```
┌─────────────────────────────────────┐
│            Electron Shell           │
│  ┌───────────────────────────────┐  │
│  │   Main Process (TypeScript)   │  │
│  │   - Window management         │  │
│  │   - IPC handlers              │  │
│  │   - RAG service (AI manager)  │  │
│  │   - Logger, Config, Paths     │  │
│  └──────────┬────────────────────┘  │
│             │ IPC                   │
│  ┌──────────▼────────────────────┐  │
│  │   Renderer Process            │  │
│  │   ┌──────────────────────┐    │  │
│  │   │ Leptos App (Rust/WASM)│    │  │
│  │   │ - Home view (grid)   │    │  │
│  │   │ - Detail demos       │    │  │
│  │   │ - Search bar         │    │  │
│  │   └──────────────────────┘    │  │
│  └───────────────────────────────┘  │
└─────────────────────────────────────┘
```

## Features

- **Rust-powered UI** — Frontend rendered via Leptos compiled to WebAssembly
- **Interactive WASM demos** — Fibonacci, Palindrome, Prime checker, string utilities, Base64, password generator, SHA-256, color converter, JSON formatter/validator
- **Searchable app grid** — Filter demos by name/description
- **RAG infrastructure** — Extensible retrieval-augmented generation backend with configurable LLM, vector store, and embedding providers
- **Cross-platform packaging** — Builds for macOS (dmg), Windows (nsis), Linux (AppImage)

## Prerequisites

- [Rust](https://rustup.rs/) with `wasm32-unknown-unknown` target:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- [Trunk](https://trunkrs.dev/) — WASM bundler:
  ```bash
  cargo install trunk
  ```
- [Bun](https://bun.sh/) — JavaScript runtime and package manager
- [Tailwind CSS](https://tailwindcss.com/) CLI (managed via npm)

## Getting Started

### Development

```bash
# Install Node dependencies
bun install

# Launch Electron with Leptos frontend (hot-reload for Rust via Trunk)
./scripts/dev-electron.sh
```

For standalone frontend development (browser only):
```bash
cd frontend && ./serve.sh
```

### Production Build

```bash
bun run build:electron
```

Output is written to `release/${version}/`.

## Project Structure

```
├── electron/               # Electron main process
│   ├── main.ts             # App entry point
│   ├── preload.ts          # Context bridge
│   ├── ipc/                # IPC handlers
│   ├── services/           # RAG manager service
│   ├── types/              # TypeScript interfaces
│   └── utils/              # Config, logger, paths
├── frontend/               # Rust/Leptos frontend
│   ├── src/main.rs         # Leptos app entry
│   ├── src/views.rs        # Home & Detail views
│   ├── src/wasm_demos.rs   # Interactive demos
│   ├── src/components.rs   # Shared components
│   ├── src/models.rs       # Data models
│   ├── src/state.rs        # Reactive state
│   ├── trunk.toml          # Trunk configuration
│   └── Cargo.toml          # Rust dependencies
├── scripts/                # Build scripts
├── src/                    # Legacy Vite/TS renderer
├── package.json            # Root Node config
├── vite.config.ts          # Vite + Electron plugin
└── electron-builder.json5  # Packaging config
```

## Scripts

| Command | Description |
|---------|-------------|
| `bun run dev` | Vite dev server (Electron + legacy TS renderer) |
| `bun run dev:electron` | Full dev stack (Leptos build + Electron) |
| `bun run build:electron` | Production build |
| `bun run preview` | Preview production build |

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Desktop shell | Electron 30 |
| Frontend UI | Rust + Leptos 0.6 |
| WASM build | Trunk |
| Styling | Tailwind CSS 3 |
| Bundler | Vite 5 |
| AI/RAG | Custom TypeScript services |
| Packaging | electron-builder 24 |

## License

MIT
