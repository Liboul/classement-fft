#!/bin/bash

# Classement FFT Simulation Script (Python Version)
# This script runs the tennis ranking simulation using Docker

set -e  # Exit on any error

echo "🎾 Classement FFT Simulation (Python)"
echo "====================================="

# Check if Docker is available
if command -v docker &> /dev/null; then
    echo "🐳 Using Docker: $(docker --version)"
else
    echo "❌ Error: Docker not found. Please install Docker."
    exit 1
fi

# Check if docker-compose is available
if command -v docker-compose &> /dev/null; then
    COMPOSE_CMD="docker-compose"
elif docker compose version &> /dev/null; then
    COMPOSE_CMD="docker compose"
else
    echo "❌ Error: docker-compose not found. Please install docker-compose."
    exit 1
fi

# Check if the docker-compose.yml file exists
if [ ! -f "docker-compose.yml" ]; then
    echo "❌ Error: docker-compose.yml not found in current directory"
    exit 1
fi

echo "📁 Project structure verified"
echo ""

# Run the simulation using Docker
echo "🚀 Starting simulation with Docker..."
echo ""

$COMPOSE_CMD up --build

echo ""
echo "✅ Simulation completed successfully!"
