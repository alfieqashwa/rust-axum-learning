# 🦀 Rust Axum Learning

Belajar Rust dari nol sampai bisa bikin web server/REST API dengan **Axum framework**.

## Struktur

```
├── lessons/              # Lesson HTML (buka di browser)
│   ├── 0001-struct-and-enum.html
│   ├── 0002-hello-world-axum.html
│   └── 0003-json-with-serde.html
├── reference/            # Cheat sheet & quick reference
│   └── serde-cheat-sheet.html
├── learning-records/     # Catatan progress belajar
├── lesson-0001-struct-enum/       # Project latihan Lesson 1
├── lesson-0002-hello-world-axum/  # Project latihan Lesson 2
└── lesson-0003-json-serde/        # Project latihan Lesson 3
```

## Lesson Track

| # | Topik | Status |
|---|-------|--------|
| 1 | Struct & Enum | ✅ |
| 2 | Hello World dengan Axum | ✅ |
| 3 | JSON Request & Response dengan Serde | ✅ |
| 4 | REST API CRUD (Todo API) | ⬜ |
| 5 | Error Handling di Axum | ⬜ |
| 6 | Database dengan SQLx | ⬜ |
| 7 | Middleware (CORS, Logging, Auth) | ⬜ |
| 8 | Testing & Deployment | ⬜ |

## Cara Pakai

### Buka lesson di browser:
```bash
cd lessons
xdg-open 0001-struct-and-enum.html   # Linux
open 0001-struct-and-enum.html       # macOS
```

### Run project latihan:
```bash
cd lesson-0001-struct-enum
cargo run
```

## Requirements

- Rust 1.96.0+ (stable)
- Cargo (bundled dengan Rust)

## Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Axum Documentation](https://docs.rs/axum)
- [Serde Documentation](https://serde.rs/)
