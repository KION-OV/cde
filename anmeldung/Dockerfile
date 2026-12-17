FROM node:24-bookworm-slim
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --omit=dev --ignore-scripts --no-audit --no-fund
COPY gate.mjs ./
USER 10001:10001
CMD ["node","gate.mjs"]
