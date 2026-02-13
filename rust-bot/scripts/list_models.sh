#!/bin/bash
source .env
echo "Checking v1 models..."
curl -s "https://generativelanguage.googleapis.com/v1/models?key=$LLM_API_KEY" | grep "\"name\"" | head -n 10
echo ""
echo "Checking v1beta models..."
curl -s "https://generativelanguage.googleapis.com/v1beta/models?key=$LLM_API_KEY" | grep "\"name\"" | head -n 10
