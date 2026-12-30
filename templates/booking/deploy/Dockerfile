FROM node:24-alpine
WORKDIR /app
RUN corepack enable pnpm
COPY package.json pnpm-lock.yaml ./
RUN pnpm install --prod --frozen-lockfile
COPY src src
USER node
EXPOSE 3000
CMD ["node", "src/server.ts"]
