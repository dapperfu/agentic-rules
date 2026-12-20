---
description: "Docker Makefile Targets"
paths:
  - "Dockerfile"
  - "**/Dockerfile"
  - "Dockerfile.*"
  - "**/Dockerfile.*"
  - "*.dockerfile"
  - "**/*.dockerfile"
  - "docker-compose*.yml"
  - "**/docker-compose*.yml"
  - "compose*.yml"
  - "**/compose*.yml"
  - ".dockerignore"
  - "**/.dockerignore"
  - "Makefile"
  - "makefile"
  - "**/Makefile"
  - "**/makefile"
---

# Docker Makefile Targets

## Requirement

ALL projects using Docker SHALL provide Makefile targets with the `docker-` prefix for Docker operations.

## Required Targets

The Makefile SHALL include the following standard targets:

1. **`docker-build`** - Build Docker images. SHALL accept optional variables for image name, tag, and build arguments.

2. **`docker-run`** - Run containers. SHALL accept optional variables for container name, ports, volumes, and environment variables.

3. **`docker-stop`** - Stop running containers. SHALL stop containers by name or label.

4. **`docker-clean`** - Clean up Docker resources. SHALL remove stopped containers, unused images, and optionally volumes and networks.

5. **`docker-logs`** - View container logs. SHALL accept container name and optional follow flag.

6. **`docker-ps`** - List running containers. SHALL show container status and basic information.

7. **`docker-compose-up`** - Start services via docker-compose. SHALL use docker-compose.yml or docker-compose.yaml.

8. **`docker-compose-down`** - Stop services via docker-compose. SHALL cleanly shut down services and optionally remove volumes.

## Optional Targets

Projects MAY include additional targets as needed:

- `docker-shell` - Open shell in running container
- `docker-exec` - Execute command in running container
- `docker-push` - Push images to registry
- `docker-pull` - Pull images from registry
- `docker-tag` - Tag images
- `docker-rm` - Remove containers
- `docker-rmi` - Remove images
- `docker-inspect` - Inspect container or image details
- `docker-stats` - Show container resource usage statistics

## Rationale

Standardized Docker Makefile targets provide:

- **Consistency**: Familiar interface across all Docker projects
- **Documentation**: Makefile targets serve as self-documenting commands
- **Automation**: Easy integration into CI/CD pipelines
- **Developer experience**: Simple commands instead of complex docker/docker-compose invocations
- **Error prevention**: Standardized targets reduce command-line errors

## Implementation

### Basic Makefile Example

```makefile
IMAGE_NAME := myapp
IMAGE_TAG := latest
CONTAINER_NAME := myapp-container

docker-build:
	docker build -t $(IMAGE_NAME):$(IMAGE_TAG) .

docker-run:
	docker run -d --name $(CONTAINER_NAME) $(IMAGE_NAME):$(IMAGE_TAG)

docker-stop:
	docker stop $(CONTAINER_NAME) || true

docker-clean: docker-stop
	docker rm $(CONTAINER_NAME) || true
	docker rmi $(IMAGE_NAME):$(IMAGE_TAG) || true
	docker system prune -f

docker-logs:
	docker logs -f $(CONTAINER_NAME)

docker-ps:
	docker ps --filter name=$(CONTAINER_NAME)

docker-compose-up:
	docker-compose up -d

docker-compose-down:
	docker-compose down
```

### Advanced Makefile Example with Variables

```makefile
IMAGE_NAME := myapp
IMAGE_TAG := $(shell git describe --tags --always --dirty)
CONTAINER_NAME := myapp-container
PORT := 8080

docker-build:
	docker build -t $(IMAGE_NAME):$(IMAGE_TAG) \
		--build-arg BUILD_DATE=$(shell date -u +'%Y-%m-%dT%H:%M:%SZ') \
		.

docker-run:
	docker run -d \
		--name $(CONTAINER_NAME) \
		-p $(PORT):8080 \
		-e ENV=development \
		$(IMAGE_NAME):$(IMAGE_TAG)

docker-shell:
	docker exec -it $(CONTAINER_NAME) /bin/sh

docker-push:
	docker push $(IMAGE_NAME):$(IMAGE_TAG)
```

### Docker Compose Integration

```makefile
COMPOSE_FILE := docker-compose.yml

docker-compose-up:
	docker-compose -f $(COMPOSE_FILE) up -d

docker-compose-down:
	docker-compose -f $(COMPOSE_FILE) down

docker-compose-logs:
	docker-compose -f $(COMPOSE_FILE) logs -f

docker-compose-ps:
	docker-compose -f $(COMPOSE_FILE) ps
```