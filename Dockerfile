FROM docker.io/library/rust:1-slim AS build_stageee
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM docker.io/library/debian:trixie-slim
RUN useradd --system --no-create-home appuser
USER appuser
COPY --from=build_stageee /app/target/release/devops-project /usr/local/bin/devops-project
EXPOSE 3000
CMD ["devops-project"]

# comment to create a merge conflict
