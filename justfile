run: run-server

thread_count := "8"

build:
    cd nq-logic/ && \
    cargo build -j {{thread_count}}
    cd frontend/ && \
    cargo build -j {{thread_count}} && \
    trunk build
    cd server/ && \
    cargo build -j {{thread_count}}
    cargo build -j {{thread_count}}
    cargo clippy

# runs server
run-server: build
    cd server/ && \
    cargo run

#runs frontend locally with trunk
run-local:
    cd frontend/ && \
    cargo build -j {{thread_count}} && \
    trunk build && \
    trunk serve

run-website:
    cd frontend/ && \
    trunk serve --address 192.168.42.117

#opens website
open-website:
    @open "http://localhost:8080/"

