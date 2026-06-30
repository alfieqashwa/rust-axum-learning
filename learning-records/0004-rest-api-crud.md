# 0004-rest-api-crud

**Date:** 2026-06-15  
**Lesson:** REST API CRUD Todo  
**Status:** Lesson created, not yet completed by student

## Summary

Lesson 4 melengkapi API dengan:
- **PUT /todos/:id** — update todo (path parameter + body JSON)
- **DELETE /todos/:id** — hapus todo
- **HTTP status codes** — return 404 kalau tidak ketemu, 200/204 untuk sukses

## Key Decisions

- **Path parameter** di Axum: `:id` di route, extract via `Path<u32>`
- **IntoResponse trait** — memungkinkan return berbagai tipe (StatusCode, Json, dll)
- Status code: `OK` (200), `NO_CONTENT` (204), `NOT_FOUND` (404)

## Next Steps

- Student perlu menyelesaikan hands-on (create project + test endpoint)
- Lesson 5: Error Handling (proper Result error handling instead of unwrap)