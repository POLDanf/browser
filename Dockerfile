# Use the official Ubuntu image for a stable C++ and Rust environment
FROM ubuntu:24.04

# Prevent interactive prompts during installation
ENV DEBIAN_FRONTEND=noninteractive

# 1. Install System Utilities and C++ Toolchain
RUN apt-get update && apt-get install -y \
    build-essential \
    cmake \
    clang \
    curl \
    git \
    pkg-config \
    libgtkmm-3.0-dev \
    libssl-dev \ 
    && rm -rf /var/lib/apt/lists/*

# 2. Install Rust for the root user
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable

# 3. Set the working directory inside the container
WORKDIR /workspace

# Keep the container alive when it starts up
CMD ["/bin/bash"]