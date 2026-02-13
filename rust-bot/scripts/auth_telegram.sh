#!/bin/bash

echo "Starting Flash Oracle Bot in INTERACTIVE mode for Authentication..."
echo "----------------------------------------------------------------"
echo "This will start the Database and the Bot temporarily."
echo "1. Enter your phone number and Login Code when prompted."
echo "2. Once you see 'Listening for stimuli...', the login is complete."
echo "3. Press Ctrl+C to stop this temporary instance."
echo "----------------------------------------------------------------"

# Ensure session file exists
touch telegram.db

# Use docker compose run to:
# 1. Auto-start the 'db' dependency.
# 2. Use the correct network/environment from docker-compose.yml.
# 3. Mount the session file correctly.
# 4. Provide interactive TTY (-it is implied by tty: true in yaml, but good to be explicit).
docker compose run --rm app

echo ""
echo "----------------------------------------------------------------"
echo "Session generated/updated."
echo "You can now start the full stack with: docker compose up -d"
