#!/bin/bash
source .env

API_KEY="$LLM_API_KEY"

test_model() {
    MODEL=$1
    VERSION=$2
    echo "Testing ${MODEL} on ${VERSION}..."
    curl -s -X POST \
      -H "Content-Type: application/json" \
      "https://generativelanguage.googleapis.com/${VERSION}/models/${MODEL}:embedContent?key=${API_KEY}" \
      -d '{
        "content": {
          "parts": [{
            "text": "Hello world"
          }]
        }
      }'
    echo ""
}

test_model "text-embedding-004" "v1"
test_model "text-embedding-004" "v1beta"
test_model "embedding-001" "v1"
test_model "embedding-001" "v1beta"
