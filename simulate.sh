#!/bin/bash

# Classement FFT Simulation Script
# This script runs the tennis ranking simulation

set -e  # Exit on any error

echo "🎾 Classement FFT Simulation"
echo "=============================="

# Check if Python 3 is available
if command -v python3 &> /dev/null; then
    PYTHON_CMD="python3"
elif command -v python &> /dev/null; then
    PYTHON_CMD="python"
else
    echo "❌ Error: Python not found. Please install Python 3."
    exit 1
fi

echo "🐍 Using Python: $($PYTHON_CMD --version)"

# Check if the main.py file exists
if [ ! -f "main.py" ]; then
    echo "❌ Error: main.py not found in current directory"
    exit 1
fi

# Check if the lib directory exists
if [ ! -d "lib" ]; then
    echo "❌ Error: lib directory not found"
    exit 1
fi

echo "📁 Project structure verified"
echo ""

# Run the simulation
echo "🚀 Starting simulation..."
echo ""

$PYTHON_CMD main.py

echo ""
echo "✅ Simulation completed successfully!"
