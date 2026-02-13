#!/bin/bash
source .env
curl -s "https://generativelanguage.googleapis.com/v1/models?key=$LLM_API_KEY" > v1_models.json
curl -s "https://generativelanguage.googleapis.com/v1beta/models?key=$LLM_API_KEY" > v1beta_models.json

echo "=== v1 Models supporting embedContent ==="
grep -B 5 "embedContent" v1_models.json

echo "=== v1beta Models supporting embedContent ==="
grep -B 5 "embedContent" v1beta_models.json
