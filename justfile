run: run-server

thread_count := "8"

# runs server
run-server:
    cd frontend/ && \
    cargo build -j {{thread_count}}
    cd server/ && \
    cargo build -j {{thread_count}} && \
    cargo run

#runs frontend locally with trunk
run-local:
    cd frontend/ && \
    cargo build -j {{thread_count}} && \
    trunk build && \
    trunk serve

#opens website
open-website:
    @open "http://localhost:8080/"

