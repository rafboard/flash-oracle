# Implementación de Logs Centralizados con Loki y Grafana

Este documento detalla cómo añadir **Loki** (agregador de logs) a la pila actual para visualizar los logs de la aplicación directamente en Grafana, correlacionándolos con las métricas de Prometheus.

> **⚠️ Nota para usuarios de Mac (Docker Desktop):**
> Debido a cómo Docker Desktop gestiona las máquinas virtuales en macOS, montar volúmenes de logs (`/var/lib/docker/...`) en un contenedor Promtail es problemático.
>
> **La solución recomendada para Mac** (y la más limpia para producción) es usar el **Docker Driver de Loki**. Esto envía los logs directamente desde el motor de Docker a Loki, sin necesidad de un contenedor "sidecar" de Promtail.

---

## Paso 1: Instalar el Plugin de Docker para Loki

Este paso se ejecuta una sola vez en la máquina host (tu Mac) para permitir que Docker hable con Loki.

```bash
docker plugin install grafana/loki-docker-driver:latest --alias loki --grant-all-permissions
```

Verifica que esté instalado:
```bash
docker plugin ls
```

---

## Paso 2: Crear Configuración de Loki

Crea el archivo `projects/flash-oracle/rust-bot/config/loki-config.yml`:

```yaml
auth_enabled: false

server:
  http_listen_port: 3100

common:
  path_prefix: /loki
  storage:
    filesystem:
      chunks_directory: /loki/chunks
      rules_directory: /loki/rules
  replication_factor: 1
  ring:
    instance_addr: 127.0.0.1
    kvstore:
      store: inmemory

schema_config:
  configs:
    - from: 2020-10-24
      store: boltdb-shipper
      object_store: filesystem
      schema: v11
      index:
        prefix: index_
        period: 24h

ruler:
  alertmanager_url: http://localhost:9093
```

---

## Paso 3: Actualizar `docker-compose.yml`

Modifica tu archivo `docker-compose.yml` para añadir el servicio `loki` y configurar el driver de logging en el servicio `app`.

### 3.1 Añadir servicio Loki

```yaml
  loki:
    image: grafana/loki:latest
    container_name: flash_oracle_loki
    ports:
      - "3100:3100"
    volumes:
      - ./config/loki-config.yml:/etc/loki/local-config.yaml
    command: -config.file=/etc/loki/local-config.yaml
```

### 3.2 Configurar el Bot para enviar logs a Loki

Modifica el servicio `app` (y `db` si quieres sus logs también) para usar el driver `loki`.

**⚠️ IMPORTANTE:** Al usar este driver, `docker logs flash_oracle_bot` dejará de mostrar output en la terminal por defecto, ya que todo se envía a Loki.

```yaml
  app:
    # ... resto de configuración ...
    depends_on:
      - loki  # Asegura que Loki arranque antes
      - db
    logging:
      driver: loki
      options:
        loki-url: "http://host.docker.internal:3100/loki/api/v1/push"
        loki-batch-size: "400"
```

*Nota: Usamos `host.docker.internal` para que el motor de Docker (que corre fuera de la red del compose) pueda ver el puerto 3100 expuesto por el contenedor Loki.*

---

## Paso 4: Configurar Grafana

1. Reinicia la pila completa:
   ```bash
   docker-compose up -d --remove-orphans
   ```

2. Entra en Grafana (`http://localhost:3001`).
3. Ve a **Connections** > **Data Sources** > **Add data source**.
4. Selecciona **Loki**.
5. En la URL, pon: `http://loki:3100` (nombre del servicio interno).
6. Haz clic en **Save & Test**.

---

## Paso 5: Visualizar Logs

1. Ve a **Explore** en el menú de la izquierda.
2. Asegúrate de que el origen de datos sea **Loki**.
3. Usa el constructor de queries (Label filters):
   * Selecciona `compose_service` = `app`
4. Deberías ver los logs de texto de tu aplicación Rust.

Ahora puedes crear un Dashboard que tenga un panel de "Logs" junto a tus gráficas de métricas.
