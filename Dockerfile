FROM rust:1.68.2 AS builder

WORKDIR /usr/src/agro-finance-service

COPY . .

RUN cargo install diesel_cli
RUN cargo install --path .

CMD ["agro-finance-api"]