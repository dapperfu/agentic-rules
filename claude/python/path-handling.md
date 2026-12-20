---
description: "Python Path Handling"
paths:
  - "*.py"
  - "**/*.py"
---

# Python Path Handling

## Requirement

Python code SHALL use `pathlib.Path` for all file and directory path operations instead of string paths.

### Path Library Usage

- SHALL use `pathlib.Path` for all path operations
- SHALL NOT use `os.path` functions (use Path methods instead)
- SHALL use `pathlib` for cross-platform path handling
- SHALL use Path objects throughout code, not convert to strings unnecessarily

### Path Validation

- SHALL validate paths before use (existence, permissions, etc.)
- SHALL handle path errors appropriately
- SHALL use Path methods for path manipulation (join, resolve, etc.)

### Cross-Platform Considerations

- SHALL use Path for cross-platform compatibility
- SHALL NOT hardcode path separators (`/` or `\`)
- SHALL use Path methods that handle platform differences automatically

## Rationale

Using `pathlib.Path` provides:

- **Modern API**: Object-oriented path handling (Python 3.4+)
- **Cross-Platform**: Automatic handling of path separators across platforms
- **Type Safety**: Path objects are distinct from strings
- **Readability**: More readable than string concatenation
- **Functionality**: Rich set of methods for path operations
- **Standards**: Recommended approach in Python 3.4+

## Implementation

### Basic Path Operations

```python
from pathlib import Path

# Create Path objects
config_file = Path("config.toml")
data_dir = Path("data")
user_home = Path.home()
current_dir = Path.cwd()

# Join paths
config_path = data_dir / "config" / "app.toml"
full_path = user_home / ".config" / "app" / "config.toml"

# Resolve absolute path
absolute_path = config_file.resolve()
```

### File Operations

```python
from pathlib import Path

file_path = Path("data.txt")

# Check existence
if file_path.exists():
    # Read file
    content = file_path.read_text()
    
    # Write file
    file_path.write_text("new content")
    
    # Check if file or directory
    if file_path.is_file():
        size = file_path.stat().st_size
    
    if file_path.is_dir():
        files = list(file_path.iterdir())
```

### Directory Operations

```python
from pathlib import Path

data_dir = Path("data")

# Create directory (with parents)
data_dir.mkdir(parents=True, exist_ok=True)

# List directory contents
for item in data_dir.iterdir():
    if item.is_file():
        print(f"File: {item}")
    elif item.is_dir():
        print(f"Directory: {item}")

# Find files
python_files = list(data_dir.glob("*.py"))
all_files = list(data_dir.rglob("*"))  # Recursive
```

### Path Validation

```python
from pathlib import Path
from typing import Optional

def validate_config_path(path: str) -> Path:
    """Validate and return Path object."""
    config_path = Path(path)
    
    if not config_path.exists():
        raise FileNotFoundError(f"Config file not found: {config_path}")
    
    if not config_path.is_file():
        raise ValueError(f"Path is not a file: {config_path}")
    
    if not config_path.is_absolute():
        config_path = config_path.resolve()
    
    return config_path
```

### Replacing os.path

```python
from pathlib import Path

# Old way (os.path)
import os
old_path = os.path.join("data", "config", "app.toml")
if os.path.exists(old_path):
    dirname = os.path.dirname(old_path)
    basename = os.path.basename(old_path)

# New way (pathlib)
new_path = Path("data") / "config" / "app.toml"
if new_path.exists():
    dirname = new_path.parent
    basename = new_path.name
    stem = new_path.stem  # filename without extension
    suffix = new_path.suffix  # extension
```

### Cross-Platform Paths

```python
from pathlib import Path

# Path automatically handles platform differences
# Works on Windows, Linux, macOS

# Windows: Path("data\\config\\app.toml")
# Unix: Path("data/config/app.toml")
# Both work the same way

config_path = Path("data") / "config" / "app.toml"

# Convert to string when needed (e.g., for external APIs)
str_path = str(config_path)
```

### Path in Function Signatures

```python
from pathlib import Path
from typing import Union

def process_file(file_path: Path) -> str:
    """Process file using Path object."""
    if not file_path.exists():
        raise FileNotFoundError(f"File not found: {file_path}")
    
    return file_path.read_text()

# Accept both Path and string
def process_file_flexible(file_path: Union[Path, str]) -> str:
    """Process file, accepting Path or string."""
    path = Path(file_path)  # Convert string to Path if needed
    return path.read_text()
```

### Working with Relative Paths

```python
from pathlib import Path

# Resolve relative paths
relative_path = Path("config.toml")
absolute_path = relative_path.resolve()  # Resolves to absolute path

# Get relative path from base
base = Path("/home/user/project")
target = Path("/home/user/project/data/config.toml")
relative = target.relative_to(base)  # Path("data/config.toml")
```

## Integration

This rule works in conjunction with:

- `python/toml-config.md` - Configuration file paths
- `python/input-validation.md` - Validating file paths
- `python/exception-handling.md` - Handling path-related errors
