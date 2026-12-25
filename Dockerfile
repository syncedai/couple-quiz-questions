# Installs the published npm package, so nothing is copied from this repository.
ARG VERSION=0.1.0

FROM node:22-alpine AS install
ARG VERSION
WORKDIR /app
RUN npm install --omit=dev --no-audit --no-fund couple-quiz-questions@${VERSION}

FROM alpine:3.22
ARG VERSION
LABEL org.opencontainers.image.title="couple-quiz-questions" \
      org.opencontainers.image.description="Deals would-you-rather, newlywed-game and guess-my-answer questions from an original offline deck." \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.url="https://syncedai.app/" \
      org.opencontainers.image.source="https://github.com/syncedai/couple-quiz-questions" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.vendor="Synced" \
      io.modelcontextprotocol.server.name="app.syncedai/couple-quiz-questions"
RUN apk add --no-cache nodejs && adduser -D app
COPY --from=install /app /app
ENV NODE_ENV=production
USER app
ENTRYPOINT ["node", "/app/node_modules/couple-quiz-questions/dist/mcp.js"]
