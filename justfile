thread_count := "8"

build:
    clear
    cd frontend/ && trunk build
    cargo clippy --workspace -j {{thread_count}}

watch: build
    cd frontend/ && trunk watch & \
    cargo watch --quiet --clear --exec run

run: build
    cargo run

# TODO release build
