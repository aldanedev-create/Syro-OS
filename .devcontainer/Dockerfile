FROM mcr.microsoft.com/devcontainers/rust:1-bookworm

ARG DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       build-essential \
       ca-certificates \
       clang \
       curl \
       dosfstools \
       file \
       gdisk \
       git \
       lld \
       llvm \
       mtools \
       nasm \
       ovmf \
       pkg-config \
       qemu-system-x86 \
       qemu-utils \
       python3 \
       python3-pip \
       python3-venv \
       xz-utils \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

# Keep large Cargo registries and build output in the Codespaces workspace so
# they are visible, measurable, and removable without touching the image.
ENV CARGO_HOME=/workspaces/.cargo \
    CARGO_TARGET_DIR=/workspaces/.cargo-target \
    CARGO_NET_GIT_FETCH_WITH_CLI=true
