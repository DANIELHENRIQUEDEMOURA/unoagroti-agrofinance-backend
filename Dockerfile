FROM rust:1.68.2 AS builder

WORKDIR /usr/src/agro-finance-service

COPY . .

RUN cargo install diesel_cli
RUN cargo install --path .

EXPOSE 8080

# FROM debian:bullseye-slim

# WORKDIR /usr/src/agro-finance-service

# RUN apt-get update
# RUN apt-get install -y libpq5 libmariadb-dev libsqlite3-dev

# COPY --from=builder /usr/src/agro-finance-service /usr/src/agro-finance-service
# COPY --from=builder /usr/local/cargo/bin/agro-finance-api /usr/local/bin/agro-finance-api
# COPY --from=builder /usr/local/cargo/bin/diesel /usr/local/bin/diesel

CMD ["agro-finance-api"]