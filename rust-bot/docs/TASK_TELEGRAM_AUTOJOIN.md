# Technical Task: Telegram Auto-Join Feature

**Status:** Pending Implementation
**Target Module:** `src/ingestion/telegram.rs`
**Goal:** Automatically join Telegram channels listed in `channels.json` if the user is not already a member.

## 1. Problem
Currently, the bot only listens to channels the user has manually joined. If `channels.json` contains new channels, the bot resolves them but receives no messages until manual intervention.

## 2. Implementation Logic

Modify the channel resolution loop in `TelegramIngestor::run_internal`.

**Current Logic:**
```rust
match client.resolve_username(channel_name).await {
    Ok(Some(peer)) => {
        let id = peer.id().bare_id();
        target_ids.push(id);
    }
    ...
}
```

**New Logic (Pseudo-code):**
```rust
match client.resolve_username(channel_name).await {
    Ok(Some(chat)) => {
        // 1. Resolve ID
        let id = chat.id().bare_id();
        
        // 2. Check InputChannel casting
        if let Some(input_channel) = chat.pack().to_input_channel() {
            // 3. Try to Join
            // Grammers `join_chat` or similar method?
            // Actually `client.join_chat(&chat)` exists.
            
            tracing::info!("Checking membership for {}", channel_name);
            match client.join_chat(&chat).await {
                Ok(_) => tracing::info!("Successfully joined (or already in) {}", channel_name),
                Err(e) => tracing::warn!("Failed to join {}: {}", channel_name, e),
            }
        }
        
        target_ids.push(id);
    }
    ...
}
```

## 3. Library Specifics (grammers)
*   Method: `client.join_chat(chat: &PackedChat)` or `client.invoke(&functions::channels::JoinChannel { ... })`.
*   Note: `grammers` high-level client has `join_chat`.

## 4. Definition of Done
1.  Add a new channel (e.g., `@Telegram`) to `channels.json`.
2.  Restart the bot.
3.  Logs should show: `Successfully joined @Telegram`.
4.  Bot begins receiving messages from that channel immediately.
