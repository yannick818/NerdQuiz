thread_count := "8"

run: run-live

build:
    clear
    cd frontend/ && trunk build
    cargo clippy --workspace -j {{thread_count}}

run-live: build
    cd frontend/ && trunk watch & \
    cargo watch -q -c -x run

run-static: build
    cargo run

