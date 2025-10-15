# Etapa de build do MegaStore
FROM rust:1.81 AS builder
WORKDIR /usr/src/megastore
COPY . .
RUN cargo build --release

# Etapa final
FROM python:3.12-slim
WORKDIR /app

RUN apt-get update && apt-get install -y \
    curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/src/megastore/target/release/megastore_search /usr/local/bin/megastore_search
COPY data /app/data
COPY app.py /app/app.py
COPY requirements.txt /app/requirements.txt

RUN pip install --no-cache-dir -r requirements.txt

EXPOSE 5000
CMD ["python", "app.py"]
