# 0003-json-with-serde

**Date:** 2026-06-15  
**Lesson:** JSON Request & Response dengan Serde  
**Status:** Lesson created, not yet completed by student

## Summary

Lesson 3 dibuat dengan fokus pada:
- Konsep Serde sebagai serialization framework
- `#[derive(Serialize, Deserialize)]` attribute
- Integrasi dengan Axum (`Json<T>` extractor)
- Step-by-step hands-on: menyambungkan `todo_api` ke HTTP endpoint

## Key Decisions

- **Gunakan `Mutex<Vec<Todo>>` sebagai state** — sederhana untuk pemula, tapi perlu dicatat bahwa ini bukan production-ready (Lesson 6 akan ganti dengan database)
- **Mulai dengan GET & POST saja** — PUT & DELETE ditunda ke Lesson 4 (REST API CRUD)
- **Masih pakai `.unwrap()`** — proper error handling di Lesson 5

## Student Notes

- Alfie sempat stuck di `process_action` function yang kosong — sudah diisi dengan penjelasan komentar Indonesia
- Alfie bingung cara run project setelah `cargo build` — perlu diingatkan bahwa `cargo run` adalah cara termudah
- Tertarik untuk lanjut ke web API setelah melihat bahwa CLI output "gini doank"

## Next Steps

- Alfie perlu menyelesaikan hands-on section (update Cargo.toml + main.rs todo-api)
- Setelah itu, lanjut ke Lesson 4: REST API CRUD (PUT, DELETE, proper routing)
