thread_count := "8"

build:
    clear
    cd frontend/ && trunk build
    cargo clippy --workspace -j {{thread_count}}

# TODO trunk should also watch nq-logic
watch: build
    cd frontend/ && trunk watch & \
    cargo watch --quiet --clear --exec run

run: build
    cargo run

release:
    clear
    cd frontend/ && trunk build --release
    cargo run --release

sql: 
    cd database/ && surreal sql --pretty --conn file:nq.db --namespace nq_ns --database nq_db

backup:
    surreal export \
        --conn file:database/nq.db --namespace nq_ns --database nq_db \
        db_backup/nq_backup_$(date +'%Y%m%d%H%M%S').surql

# does only recreate missing items
import file: 
    surreal import --conn file:database/nq.db --namespace nq_ns --database nq_db {{file}}

