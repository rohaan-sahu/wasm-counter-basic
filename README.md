# Rust WASM Counter

A simple counter app built with Rust, WebAssembly, and Actix-web.

The counter logic is written in Rust and compiled to WebAssembly. The UI is plain HTML and CSS. The server is built with Actix-web.

https://github.com/user-attachments/assets/cbd83912-ab14-4681-abe0-0e28629fc7f1

---

## How it works

```
Rust (lib.rs)
    ↓ compiled by wasm-pack
WebAssembly (wasm/pkg/)
    ↓ served by
Actix-web server (src/main.rs)
    ↓ loaded by
Browser
```

---

## Prerequisites

Make sure you have the following installed before running the project.

**1. Rust**

Check if Rust is installed:
```bash
rustup --version
```
If not installed, get it from https://rustup.rs

**2. wasm-pack**

Check if wasm-pack is installed:
```bash
wasm-pack --version
```
If not installed:
```bash
cargo install wasm-pack
```

---

## Running the project

**Step 1 — Clone the repo**
```bash
git clone <your-repo-url>
cd wasm-counter
```

**Step 2 — Build the WebAssembly module**
```bash
cd wasm
wasm-pack build --target web
```
This compiles the Rust counter logic into WebAssembly and generates the `wasm/pkg/` folder.

**Step 3 — Start the server**
```bash
cd ..
cargo run
```

**Step 4 — Open your browser**
```
http://localhost:8080
```

---

## Project structure

```
wasm-counter/
├── Cargo.toml        ← root package + workspace
├── src/
│   └── main.rs       ← Actix-web server
├── wasm/
│   ├── Cargo.toml    ← wasm-bindgen dependencies
│   └── src/
│       └── lib.rs    ← counter logic (Rust → WASM)
└── static/
    ├── index.html    ← UI
    └── styles.css    ← styling
```

---

## Tech stack

| Part | Technology |
|---|---|
| Counter logic | Rust → WebAssembly |
| HTTP server | Actix-web |
| UI | HTML + CSS |
| WASM build tool | wasm-pack |
