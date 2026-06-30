# 0002-hello-world-axum

**Tanggal:** 2026-06-10
**Lesson:** 0002 — Hello World dengan Axum
**Status:** ✅ Completed

## Apa yang dipelajari
- Setup project Rust dengan Axum framework
- Cara menambahkan dependencies di Cargo.toml
- Membuat async handler function
- Routing dasar dengan `Router::new().route()`
- Path parameter dengan `axum::extract::Path`
- Menjalankan server dengan Tokio runtime (`#[tokio::main]`)
- Testing endpoint dengan `curl`

## Key Insights
- Axum handler = async function yang return `IntoResponse`
- `#[tokio::main]` adalah macro untuk menyalakan async runtime
- Path parameter pakai syntax `:name` di route, extract dengan `Path<T>`
- Compile pertama selalu lama di Rust (compile dependencies dari source)
- Axum 0.8 + Tokio 1 adalah kombinasi stable terbaru

## Catatan
- Rust version: 1.96.0 (stable, May 2026)
- Axum version: 0.8
- Tokio version: 1 (full features)
- Alfie sudah pernah install Rust, hanya perlu update ke stable

## Next Steps
- Lesson 3: JSON Request & Response dengan Serde
- Lesson 4: Struct & Enum untuk model data API
- Lesson 5: Error handling di Axum
