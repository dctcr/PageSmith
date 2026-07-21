# PageSmith

**PageSmith** is a local educational relational database written in Rust.

It is built to explore database internals from first principles: SQL parsing, query planning, heap storage, page-based persistence, catalog metadata, and a simple interactive REPL.

PageSmith is currently at **v0.1.0**, focused on establishing a clean foundation rather than production-grade performance or SQL completeness.

---

## Current Status

PageSmith currently supports a small local SQL workflow:

```sql
CREATE TABLE users (id INT, name TEXT, active BOOL);
INSERT INTO users VALUES (1, 'Fatima', true);
SELECT * FROM users;
SELECT id, name FROM users WHERE active = true;
```

It also supports local persistence through a custom binary database file. Tables and inserted rows survive process restarts.

---

## Features

### Implemented in v0.1.0

- Local SQL-like REPL
- Custom binary database file
- Fixed-size page storage
- Catalog persistence
- Table creation
- Row insertion
- Full table scans
- Simple projection with `SELECT`
- Simple equality filtering with `WHERE`
- Basic data types:
  - `INT`
  - `TEXT`
  - `BOOL`
- REPL meta-commands:
  - `.help`
  - `.tables`
  - `.schema`
  - `.exit`
  - `.quit`

### Not Yet Implemented

- `UPDATE`
- `DELETE`
- indexes
- joins
- transactions
- rollback
- write-ahead logging
- aggregate functions
- network/server mode
- full SQL compatibility

PageSmith is intentionally small right now. The goal is to to grow it in understandable layers.

---

## Example Session

```text
PageSmith v0.1.0
Opened database: ./pagesmith.db
Type .help for help.

pagesmith> CREATE TABLE users (id INT, name TEXT, active BOOL);
ok

pagesmith> INSERT INTO users VALUES (1, 'Fatima', true);
inserted 1 row

pagesmith> INSERT INTO users VALUES (2, 'Anthony', false);
inserted 1 row

pagesmith> SELECT * FROM users;
+----+---------+--------+
| id | name    | active |
+----+---------+--------+
| 1  | Fatima  | true   |
| 2  | Anthony | false  |
+----+---------+--------+
2 rows

pagesmith> SELECT id, name FROM users WHERE active = true;
+----+--------+
| id | name   |
+----+--------+
| 1  | Fatima |
+----+--------+
1 row
```

---

## Installation

### Prerequisites

- Rust toolchain
- Cargo

Check your Rust installation:

```bash
rustc --version
cargo --version
```

---

## Running PageSmith

Clone the repository:

```bash
git clone https://github.com/Dctcr/pagesmith.git
cd pagesmith
```

Run with the default local database file:

```bash
cargo run
```

Run with a custom database path:

```bash
cargo run -- ./pagesmith.db
```

Build the binary:
```bash
cargo build
```

Build an optimized release binary:
```bash
cargo build --release
```

---

## Supported SQL

PageSmith currently supports a deliberately small SQL subset.

### `CREATE TABLE`

```sql
CREATE TABLE users (id INT, name TEXT, active BOOL);
```

### `INSERT INTO`

```sql
INSERT INTO users VALUES (1, 'Fatima', true);
```

### `SELECT *`

```sql
SELECT * FROM users;
```

### `SELECT` with projection

```sql
SELECT id, name FROM users;
```

### `SELECT` with equality filter

```sql
SELECT id, name FROM users WHERE active = true;
SELECT name FROM users WHERE id = 1;
SELECT id FROM users WHERE name = 'Fatima';
```

---

## REPL Commands

| Command | Description |
|   ---   |     ---     |
| `.help` | Show available REPL commands |
| `.tables` | List tables in the database |
| `.schema` | Show table schemas |
| `.exit` | Exit the REPL |
| `.quit` | Exit the REPL |

---

## Architecture

PageSmith is organized into simple internal layers:

```text
SQL input
  -> lexer
  -> parser
  -> AST
  -> planner
  -> executor
  -> catalog
  -> heap storage
  -> pager
  -> database file
```

### Main modules

```text
src/
  main.rs
  lib.rs
  error.rs
  types.rs

  catalog/
    schema.rs
    catalog_store.rs

  execution/
    engine.rs
    planner.rs
    plan.rs
    executor.rs
    result.rs

  repl/
    shell.rs
    meta.rs
    output.rs

  sql/
    token.rs
    lexer.rs
    ast.rs
    parser.rs

  storage/
    page.rs
    pager.rs
    heap.rs
    row.rs
    file.rs
```

### High-level responsibilities

| Module | Responsibility |
|  ---   |      ---       |
| `repl` | Interactive shell, meta-commands, output formatting |
| `sql` | Tokenizing and parsing SQL into an AST |
| `execution` | Planning and executing statements |
| `catalog` | Managing table schemas and root page references |
| `storage` | Page layout, row encoding, heap pages, file-backed persistence |
| `types` | Shared database types such as `DataType` and `Value` |

---

## Storage Model

PageSmith stores data in a local binary database file.

The MVP storage layout is:
```text
Page 0      database header
Page 1      catalog root page
Page 2+     table heap pages
```

Each table currently uses heap pages and full table scans.

Rows are encoded into binary cells and stored inside fixed-size slotted pages. This keeps the storage model close to real database internals while remaining small enough to understand and extend.

---

## Development

Run a compile check:

```bash
cargo check
```

Run the project:

```bash
cargo run -- ./pagesmith.db
```

Run tests:

```bash
cargo test
```

Format code:

```bash
cargo fmt
```

Run Clippy:

```bash
cargo clippy
```

---

## Roadmap

### v0.1.x Foundation

- [x] Local REPL
- [x] SQL lexer
- [x] SQL parser
- [x] Basic AST
- [x] Query planner
- [x] Query executor
- [x] Custom page format
- [x] Row encoding
- [x] Heap table storage
- [x] Catalog persistence
- [x] Basic `CREATE TABLE`
- [x] Basic `INSERT`
- [x] Basic `SELECT`
- [x] Simple `WHERE` equality filters

### Planned MVP Improvements

- [ ] Add integration tests
- [ ] Add parser tests
- [ ] Add row codec tests
- [ ] Add page layout tests
- [ ] Improve parse error messages
- [ ] Add `.schema table_name`
- [ ] Add `DROP TABLE`
- [ ] Add `DELETE`
- [ ] Add `UPDATE`
- [ ] Add `LIMIT`
- [ ] Add `ORDER BY`
- [ ] Add `COUNT(*)`

### Future Systems Work

- [ ] Multi-page catalog storage
- [ ] Free page tracking
- [ ] Single-column indexes
- [ ] B-tree or B+tree storage
- [ ] Basic transaction boundaries
- [ ] Write-ahead logging
- [ ] Crash recovery
- [ ] Query optimizer experiments
- [ ] File format versioning and migration support

---

## License

MIT