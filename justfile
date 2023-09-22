run: run-local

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

run-website:
    cd frontend/ && \
    trunk serve --address 192.168.42.117

#opens website
open-website:
    @open "http://localhost:8080/"

