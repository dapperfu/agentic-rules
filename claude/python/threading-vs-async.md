---
description: "Python Threading vs Async"
paths:
  - "*.py"
  - "**/*.py"
---

# Python Threading vs Async

## Requirement

Python code SHALL use the appropriate concurrency model based on the nature of the operations.

### When to Use Threading

- CPU-bound operations that can benefit from parallel execution
- Operations that require true parallelism (GIL limitations)
- I/O-bound operations when async libraries are not available
- Operations that need to run in background threads

### When to Use Async

- I/O-bound operations (network requests, file I/O, database queries)
- Operations that can benefit from concurrent execution without parallelism
- When async-compatible libraries are available
- High-concurrency scenarios with many I/O operations

### When to Use concurrent.futures

- CPU-bound operations that need parallel execution
- Operations that need thread/process pools
- When you need both threading and multiprocessing options

## Rationale

Choosing the right concurrency model provides:

- **Performance**: Optimal performance for the specific use case
- **Efficiency**: Avoids unnecessary overhead (threads for I/O, async for CPU)
- **Scalability**: Async scales better for I/O-bound high-concurrency scenarios
- **Simplicity**: Using the right tool makes code simpler
- **Resource Usage**: Proper model uses resources efficiently

## Implementation

### Threading for CPU-Bound Operations

```python
import threading
from concurrent.futures import ThreadPoolExecutor

def cpu_intensive_task(n: int) -> int:
    """CPU-intensive computation."""
    total = 0
    for i in range(n):
        total += i ** 2
    return total

# Use ThreadPoolExecutor for CPU-bound tasks
def process_cpu_tasks(data: list[int]) -> list[int]:
    """Process CPU-bound tasks in parallel."""
    with ThreadPoolExecutor(max_workers=4) as executor:
        results = list(executor.map(cpu_intensive_task, data))
    return results
```

### Async for I/O-Bound Operations

```python
import asyncio
import aiohttp

async def fetch_url(url: str) -> str:
    """Fetch URL asynchronously."""
    async with aiohttp.ClientSession() as session:
        async with session.get(url) as response:
            return await response.text()

async def fetch_multiple_urls(urls: list[str]) -> list[str]:
    """Fetch multiple URLs concurrently."""
    tasks = [fetch_url(url) for url in urls]
    return await asyncio.gather(*tasks)
```

### Threading for I/O When Async Not Available

```python
import threading
import requests
from concurrent.futures import ThreadPoolExecutor

def fetch_url_sync(url: str) -> str:
    """Fetch URL synchronously (blocking I/O)."""
    response = requests.get(url)
    return response.text

def fetch_multiple_sync(urls: list[str]) -> list[str]:
    """Fetch multiple URLs using threads (when async not available)."""
    with ThreadPoolExecutor(max_workers=10) as executor:
        results = list(executor.map(fetch_url_sync, urls))
    return results
```

### concurrent.futures for Flexibility

```python
from concurrent.futures import ThreadPoolExecutor, ProcessPoolExecutor
import multiprocessing

def cpu_bound_task(n: int) -> int:
    """CPU-bound task."""
    return sum(i ** 2 for i in range(n))

# ThreadPoolExecutor (limited by GIL for CPU-bound)
def process_with_threads(data: list[int]) -> list[int]:
    """Process with threads (limited parallelism for CPU-bound)."""
    with ThreadPoolExecutor(max_workers=4) as executor:
        return list(executor.map(cpu_bound_task, data))

# ProcessPoolExecutor (true parallelism for CPU-bound)
def process_with_processes(data: list[int]) -> list[int]:
    """Process with processes (true parallelism)."""
    with ProcessPoolExecutor(max_workers=multiprocessing.cpu_count()) as executor:
        return list(executor.map(cpu_bound_task, data))
```

### Hybrid Approach

```python
import asyncio
from concurrent.futures import ThreadPoolExecutor

async def async_with_threading() -> None:
    """Use async for I/O, threads for CPU-bound operations."""
    loop = asyncio.get_event_loop()
    
    # I/O-bound: use async
    async with aiohttp.ClientSession() as session:
        data = await fetch_data(session)
    
    # CPU-bound: use thread pool
    with ThreadPoolExecutor() as executor:
        processed = await loop.run_in_executor(
            executor,
            cpu_intensive_processing,
            data
        )
    
    return processed
```

### Decision Matrix

```python
# I/O-bound + async library available → Use async
async def fetch_data() -> dict:
    async with aiohttp.ClientSession() as session:
        # Use async
        pass

# I/O-bound + no async library → Use threading
def fetch_data() -> dict:
    with ThreadPoolExecutor() as executor:
        # Use threads
        pass

# CPU-bound → Use multiprocessing or threading (limited)
def process_data() -> dict:
    with ProcessPoolExecutor() as executor:
        # Use processes for true parallelism
        pass
```

## Integration

This rule works in conjunction with:

- `python/async-await-patterns.md` - Async/await patterns
- `python/multiprocessing.md` - Multiprocessing patterns
- `python/performance-profiling.md` - Profiling to choose the right model
