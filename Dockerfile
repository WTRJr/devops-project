FROM rust:1-slim

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked

RUN useradd --system --no-create-home appuser
USER appuser

EXPOSE 3000

CMD ["./target/release/devops-project"]
