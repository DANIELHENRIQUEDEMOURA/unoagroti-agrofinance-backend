FROM rust:1.68.2 AS builder

WORKDIR /usr/src/agro-finance-service

COPY . .

RUN cargo install diesel_cli
RUN cargo install --path .

FROM debian:bullseye-slim

RUN apt-get update
RUN apt-get install -y libpq5

COPY --from=builder /usr/local/cargo/bin/agro-finance-api /usr/local/bin/agro-finance-api

CMD ["agro-finance-api"]