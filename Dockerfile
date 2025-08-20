# Use Python 3.11 slim image as base
FROM python:3.11-slim

# Set working directory
WORKDIR /app

# Copy the Python script and library
COPY main.py .
COPY lib/ ./lib/

# Set environment variables
ENV PYTHONUNBUFFERED=1
ENV PYTHONPATH=/app

# Run the script when container starts
CMD ["python", "main.py"]
