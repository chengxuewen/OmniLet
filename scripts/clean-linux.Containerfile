# Reproducible clean Linux acceptance environment (Phase 0 Task 0.5).
# Container build path is committed but unverified on hosts without a container runtime.
FROM ubuntu:24.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    bash ca-certificates curl git build-essential pkg-config python3 xvfb \
    libnss3 libgbm1 libdrm2 libasound2t64 libatk1.0-0 libcups2 libgtk-3-0 \
    libx11-6 libxcomposite1 libxdamage1 libxrandr2 libxkbcommon0 libxshmfence1 \
    libpango-1.0-0 libcairo2 fonts-liberation && rm -rf /var/lib/apt/lists/*
RUN curl -fsSL https://pixi.sh/install.sh | bash
ENV PATH=/root/.pixi/bin:$PATH
WORKDIR /src
COPY . .
RUN pixi install --frozen && pixi run pnpm --dir compiler exec playwright install chromium
CMD ["bash", "-lc", "pixi run ci-all && pixi run test && pixi run pnpm --dir compiler exec playwright test"]
