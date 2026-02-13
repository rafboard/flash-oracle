# Brain Technical Specification v1.0
**Author:** Willy (AI Agent)
**Reviewer:** Rafa (Senior Software Eng)
**Date:** 2026-02-03

## 1. Architectural Overview

The "Brain" is an asynchronous, event-driven orchestration engine. It follows a **Cognitive Loop** pattern: `Perceive -> Recall -> Reason -> Act -> Reflect`.

### High-Level Components
1.  **Input Processor:** Normalizes inputs (text, voice, system events) into `Stimulus` objects.
2.  **Memory Core:** Dual-layer memory (Short-term Context Window + Long-term Vector Store).
3.  **Cognitive Engine (LLM):** The reasoning kernel handling intent classification and plan generation.
4.  **Tool Registry:** Dynamic loading and execution of capabilities.
5.  **Output Synthesizer:** Formats the final response for the specific channel.

---

## 2. Class Definitions (Pythonic Pseudo-code)

### 2.1 Core Orchestrator
The main entry point responsible for the lifecycle of a request.

```python
class BrainOrchestrator:
    def __init__(self, config: BrainConfig):
        self.memory = MemoryManager(config.vector_db_path)
        self.planner = CognitiveEngine(config.model_name)
        self.tools = ToolRegistry(config.tools_path)
    
    async def process_stimulus(self, stimulus: Stimulus) -> Response:
        # 1. Enrichment
        context = await self.memory.retrieve_context(stimulus.content)
        
        # 2. Main Thinking Loop (Max Retries: 5)
        conversation_history = self.memory.get_recent_history()
        
        while not done:
            # Generate thought/plan
            decision = await self.planner.decide(stimulus, context, conversation_history)
            
            if decision.type == 'ACTION':
                result = await self.tools.execute(decision.tool_name, decision.args)
                conversation_history.append(FunctionResult(result))
            elif decision.type == 'ANSWER':
                # 3. Reflection & Storage
                await self.memory.save_interaction(stimulus, decision.content)
                return decision.content
```

### 2.2 Memory Manager
Handles the "Context Window Constraints" vs "Infinite Recall".

```python
class MemoryManager:
    def __init__(self):
        self.episodic_store = VectorDB() # Chroma/Pinecone
        self.short_term_buffer = deque(maxlen=20) # Sliding window

    async def retrieve_context(self, query: str, top_k=5) -> str:
        """
        Semantic search to find relevant past interactions or facts.
        """
        embeddings = self.embedder.encode(query)
        results = self.episodic_store.query(embeddings, k=top_k)
        return self._format_results(results)

    async def save_interaction(self, user_msg, ai_msg):
        """
        Asynchronously summarizes and embeds the interaction if significant.
        """
        summary = await self.summarizer.condense(user_msg, ai_msg)
        self.episodic_store.add(document=summary, metadata={"timestamp": now()})
```

### 2.3 Cognitive Engine (The LLM Interface)
Abstracts the raw LLM API calls and prompt injection.

```python
class CognitiveEngine:
    def __init__(self, model: str, temperature: float = 0.0):
        self.llm_client = LLMClient(model)
        self.system_prompt = self._load_system_prompt()

    async def decide(self, stimulus, context, history) -> Decision:
        """
        Constructs the prompt and parses the LLM output into a structured Decision object.
        """
        messages = [
            {"role": "system", "content": self.system_prompt},
            {"role": "system", "content": f"RELEVANT MEMORY:\n{context}"},
            *history,
            {"role": "user", "content": stimulus.content}
        ]
        
        raw_response = await self.llm_client.generate(messages, response_format={"type": "json_object"})
        return self._parse_decision(raw_response)
```

---

## 3. Prompt Engineering Specs

### 3.1 System Prompt (The "Ego")
This is the immutable core instruction set.

```text
You are [AGENT_NAME], a highly capable autonomous intelligence.
Your goal is to solve the user's request efficiently and accurately.

CRITICAL RULES:
1. THINK FIRST: Before any action, output a thought block <think>...</think> analyzing the situation.
2. TOOLS: You have access to tools. Use them. Do not hallucinate capabilities.
3. HONESTY: If you don't know, search. If you can't search, admit it.
4. FORMAT: All outputs must be valid JSON unless speaking directly to the user.

AVAILABLE TOOLS:
{tool_definitions_json}

RESPONSE FORMAT:
If you need to use a tool:
{
  "thought": "I need to check the database for user X",
  "action": "query_database",
  "parameters": {"user_id": "X"}
}

If you are answering the user:
{
  "thought": "I have the data. I will summarize it.",
  "final_response": "The user X was found in sector 7."
}
```

### 3.2 Reflection Prompt (Post-Process)
Used by a background worker to analyze conversation quality.

```text
Analyze the following interaction log. 
Did the agent answer correctly? 
Was the tone appropriate? 
Extract any new FACTS learned about the user for the long-term memory.

Output format:
{
  "success": boolean,
  "critique": string,
  "new_facts": [string]
}
```

---

## 4. Data Models (JSON Schema)

### 4.1 Stimulus (Input)
```json
{
  "id": "uuid",
  "source": "whatsapp|telegram|api",
  "timestamp": "ISO8601",
  "sender_id": "string",
  "content": "text_body",
  "media_attachments": ["url1", "url2"]
}
```

### 4.2 Decision (Internal)
```json
{
  "type": "ACTION | ANSWER",
  "tool_name": "optional_string",
  "args": { ... },
  "content": "optional_string_for_user",
  "confidence": 0.0-1.0
}
```

---

## 5. Execution Flow (Sequence)

1.  **Ingest:** `API` -> `Stimulus` -> `BrainOrchestrator`
2.  **Recall:** `Stimulus` -> `VectorDB` -> `Related Docs`
3.  **Plan:** `History + Docs + Stimulus` -> `LLM` -> `Thought Process`
4.  **Execute (Loop):**
    *   LLM requests `WeatherTool(city="Madrid")`
    *   `ToolRegistry` executes -> returns "22°C, Sunny"
    *   LLM receives observation.
5.  **Respond:** LLM synthesizes final answer -> `OutputProcessor`.
6.  **Memorize (Async):** Interaction is summarized and stored in VectorDB.
