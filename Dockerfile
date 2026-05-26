# 第一阶段：构建
FROM rust:1-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
# 预下载依赖（利用 Docker 缓存）
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# 复制真实源码并重新构建
COPY src ./src
RUN cargo build --release

# 第二阶段：运行
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
  ca-certificates \
  libssl3 \
  xinetd \
  && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/db_rust /app/db_rust
COPY xinetd.conf /etc/xinetd.d/db_rust

# 设置时区（可选）
ENV TZ=Asia/Shanghai
RUN ln -snf /usr/share/zoneinfo/$TZ /etc/localtime && echo $TZ > /etc/timezone

EXPOSE 9999
CMD ["xinetd", "-dontfork", "-f", "/etc/xinetd.d/db_rust"]
