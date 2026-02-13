# Especificación Técnica: Robustez y Tolerancia a Fallos (Módulo Telegram)

**Estado Actual:** El código implementado en `src/ingest/telegram.rs` es funcional y correcto para una versión MVP. Implementa correctamente la lógica de Userbot (MTProto), resolución de usuarios y filtrado de mensajes.

**Objetivo:** Definir mejoras de robustez para asegurar que el bot pueda operar 24/7 sin supervisión humana, manejando desconexiones y errores transitorios.

---

## 1. Estrategia de Reconexión Automática

### Problema Identificado
Actualmente, si el stream de actualizaciones falla (ej: caída de internet, reinicio de servidores de Telegram), el método `run` termina y devuelve un error:
```rust
Err(e) => {
    tracing::error!("Telegram stream disconnected: {}", e);
    return Err(anyhow::anyhow!("Telegram stream disconnected: {}", e));
}
```
Esto detiene la ingesta de datos hasta que se reinicia el proceso manualmente.

### Especificación del Cambio
El método `run` debe envolver la lógica de conexión y streaming en un bucle supervisor infinito.

**Lógica Propuesta:**
1.  **Bucle Supervisor:** `loop { ... }` externo.
2.  **Intento de Conexión:** Dentro del bucle, ejecutar la lógica actual (`connect` -> `resolve` -> `stream`).
3.  **Captura de Fallos:** Si la conexión o el stream retornan error, no salir de la función.
4.  **Backoff Exponencial:** Esperar un tiempo prudencial antes de reintentar (ej: iniciar en 5s, duplicar hasta 60s máx).
5.  **Re-resolución:** Al reconectar, volver a resolver los `username` de los canales, por si han cambiado de ID o migrado (edge case, pero saludable).

## 2. Persistencia de Sesión

### Validación
El código actual usa `SqliteSession` con el archivo `telegram.db`.
*   **Correcto:** Esto asegura que tras el primer login interactivo, las siguientes ejecuciones (incluidas las reconexiones automáticas del punto 1) no pidan código.
*   **Nota:** Asegurarse de que el archivo `telegram.db` esté en una ruta con permisos de escritura y persistente (fuera de `/tmp` en despliegues reales).

## 3. Resolución de Canales Resiliente

### Problema Identificado
Actualmente se resuelven los canales al inicio. Si uno falla (`Err` o `None`), se loguea y se ignora.
```rust
Ok(None) => tracing::warn!("Could not resolve channel: {}", channel_name),
```
Si un canal crítico falla al arrancar (ej: timeout puntual), el bot operará ciego a ese canal indefinidamente.

### Especificación del Cambio
Implementar una cola de "reintento de resolución" para canales fallidos.
1.  Si `resolve_username` falla, añadir el nombre a una lista `pending_channels`.
2.  Crear una tarea asíncrona ligera (o usar un temporizador en el bucle principal) que intente resolver los pendientes cada X minutos.
3.  Cuando se resuelva, añadir el ID a `target_ids` dinámicamente (requiere proteger `target_ids` con `RwLock` o similar si se accede desde múltiples hilos, o hacerlo en el mismo hilo del event loop).

## 4. Configuración Externa de Canales

### Requisito
Los canales a monitorear NO deben estar hardcodeados en el `main.rs` ni pasarse como argumentos fijos. Deben cargarse desde un archivo de configuración externo para facilitar la gestión sin recompilar.

### Especificación del Archivo
*   **Formato:** JSON.
*   **Nombre:** `channels.json` (en la raíz del proyecto).
*   **Estructura:**
    ```json
    {
      "channels": [
        "WatcherGuru",
        "Tier10k",
        "db_feed",
        "Tree_News"
      ]
    }
    ```

### Lógica de Implementación
1.  **Carga al Inicio:** En el `main.rs` o en el constructor de `TelegramIngestor`, leer este archivo.
2.  **Parsing:** Usar `serde_json` para deserializar en un `Vec<String>`.
3.  **Fallback:** Si el archivo no existe o el JSON es inválido, el bot debe emitir un error crítico (`panic!`) y no arrancar, para evitar operar "ciego" por error de configuración.
4.  **Hot-Reload:** Implementar "Hot-Reload" (recargar lista si el archivo cambia sin reiniciar el bot).

---

**Conclusión:**
El código base es apto para pruebas ("Alpha"). Para pasar a "Beta/Producción" (operativa desatendida con dinero real), se recomienda implementar la **Estrategia de Reconexión Automática (Punto 1)** y la **Configuración Externa (Punto 4)** como prioridad alta.
