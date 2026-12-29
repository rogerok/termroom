[private]
default:
    @just --list

# Запустить TermRoom с аргументами командной строки
[positional-arguments]
run *args:
    cargo run -- "$@"

# Собрать отладочную версию
build:
    cargo build

# Быстро проверить все цели сборки
check:
    cargo check --all-targets

# Запустить тесты
test:
    cargo test

# Отформатировать код
fmt:
    cargo +nightly fmt --all

# Проверить форматирование и запустить Clippy
lint:
    cargo +nightly fmt --all --check
    cargo clippy --all-targets -- -D warnings
# Выполнить все проверки перед коммитом
verify: check test lint

# Восстановить терминал после аварийного выхода из TUI
reset-term:
    reset

# Очистить артефакты сборки
clean:
    cargo clean
