# 🦀 Rust Learning Roadmap (Production-Oriented)

> Goal: Become proficient in writing production-grade Rust applications.
>
> Learning strategy:
>
> - Learn one concept at a time.
> - Build something after every few topics.
> - Prefer idiomatic Rust over "just making it compile".

---

## Phase 1 — Foundations (Language Basics)

- [x] 1. Environment Setup
  - Rustup
  - Cargo
  - rustfmt
  - Clippy
  - Documentation
  - Project structure

- [x] 2. Variables
  - let
  - mut
  - const
  - Shadowing
  - Type inference

- [x] 3. Primitive Types
  - Integers
  - Floats
  - bool
  - char
  - Tuples
  - Arrays
  - Parsing

- [x] 4. Control Flow
  - if
  - loop
  - while
  - for
  - match (basic)
  - break values

- [x] 5. Functions
  - Parameters
  - Return values
  - Expressions
  - Scope
  - Code organization

- [x] 6. Ownership & Borrowing
  - Ownership
  - Move semantics
  - Copy
  - Clone
  - Borrowing
  - Mutable borrowing
  - String vs &str

---

## Phase 2 — Building Data Models

- [x] 7. Structs
  - Structs
  - Tuple structs
  - Unit structs
  - Methods
  - Associated functions
  - Self
  - Debug
  - Struct update syntax

- [ ] 8. Enums
  - Enum variants
  - match
  - if let
  - while let
  - Option
  - Result (preview)

- [ ] 9. Collections
  - Vec
  - String (deep dive)
  - HashMap
  - Ownership in collections

- [ ] 10. Modules
  - mod
  - pub
  - use
  - crate
  - super
  - Project organization

---

### 🛠 Project 1 - Guessing Game Pro

Convert the simple guessing game into a cleaner application.

Topics practiced:

- Structs
- Enums
- Modules
- Collections
- Ownership

---

## Phase 3 — Idiomatic Rust

- [ ] 11. Error Handling
  - Option
  - Result
  - ?
  - panic!
  - expect
  - Custom errors

- [ ] 12. Traits
  - Defining traits
  - Implementing traits
  - Default methods
  - Derive traits

- [ ] 13. Generics
  - Generic functions
  - Generic structs
  - Trait bounds
  - where clauses

- [ ] 14. Lifetimes
  - Borrow checker
  - Lifetime annotations
  - Elision rules
  - Static lifetime

- [ ] 15. Smart Pointers
  - Box
  - Rc
  - Arc
  - RefCell
  - Interior mutability

- [ ] 16. Iterators
  - Iterator trait
  - map
  - filter
  - fold
  - collect
  - IntoIterator

- [ ] 17. Closures
  - Capture modes
  - Fn
  - FnMut
  - FnOnce

- [ ] 18. Testing
  - Unit tests
  - Integration tests
  - doctests
  - test organization

- [ ] 19. Macros (Basics)
  - macro_rules!
  - Common macros
  - When to write macros

---

### 🛠 Project 2 - Todo CLI

Features:

- CRUD
- File persistence
- Error handling
- Tests

Topics practiced:

- Traits
- Generics
- Lifetimes
- Iterators
- Testing

---

## Phase 4 — Production Rust

- [ ] 20. File I/O
- [ ] 21. Serialization (Serde)
- [ ] 22. Logging
- [ ] 23. Configuration
- [ ] 24. CLI Applications (clap)
- [ ] 25. Async Programming
- [ ] 26. Networking
- [ ] 27. Concurrency
- [ ] 28. Performance
- [ ] 29. Unsafe Rust Essentials

---

## 🛠 Project 3 - Password Manager

Practice:

- File encryption
- Config
- Error handling
- Serialization

---

## 🛠 Project 4 - Log Analyzer

Practice:

- Large files
- Iterators
- Performance
- Parallel processing

---

## 🛠 Project 5 - Mini rsync

Practice:

- Filesystem
- Hashing
- Multithreading
- Error recovery

---

## Phase 5 — Backend Development

- [ ] 30. HTTP
- [ ] 31. Axum
- [ ] 32. Middleware
- [ ] 33. SQLx
- [ ] 34. Authentication
- [ ] 35. Background Jobs
- [ ] 36. WebSockets
- [ ] 37. Observability
- [ ] 38. Docker
- [ ] 39. Deployment

---

## 🛠 Final Project - Production Backend

Features:

- REST API
- Authentication
- PostgreSQL
- Async
- Background workers
- Logging
- Configuration
- Testing
- Docker
- CI/CD

---

## Stretch Goals

- [ ] Procedural Macros
- [ ] no_std
- [ ] Embedded Rust
- [ ] WebAssembly
- [ ] FFI with C
- [ ] Python bindings (PyO3)
- [ ] Compiler internals
- [ ] Async runtime internals

---

## Progress

| Category        | Progress          |
| --------------- | ----------------- |
| Foundations     | ██████░░░░ 6 / 6  |
| Data Models     | ░░░░░░░░░░ 0 / 4  |
| Idiomatic Rust  | ░░░░░░░░░░ 0 / 9  |
| Production Rust | ░░░░░░░░░░ 0 / 10 |
| Backend         | ░░░░░░░░░░ 0 / 10 |
| Projects        | ░░░░░░░░░░ 0 / 5  |
