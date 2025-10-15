#!/bin/bash
echo "🚀 Iniciando instalação do Sistema de Busca MegaStore..."

# Verifica Docker
if ! command -v docker >/dev/null 2>&1; then
    echo "❌ Docker não encontrado!"
    exit 1
fi

# Verifica Docker Compose
if ! command -v docker-compose >/dev/null 2>&1 && ! docker compose version >/dev/null 2>&1; then
    echo "❌ Docker Compose não encontrado!"
    exit 1
fi

echo "✅ Docker e Docker Compose encontrados."

# Build e up
docker compose up -d --build --remove-orphans
echo "✅ MegaStore iniciado. Acesse http://localhost:5000"
