---
description: "Python Secrets Management"
paths:
  - "*.py"
  - "**/*.py"
---

# Python Secrets Management

## Requirement

All Python applications SHALL handle secrets and credentials securely, following these practices.

### Never Commit Secrets

- Secrets SHALL NEVER be committed to version control
- Secrets SHALL NOT appear in code, configuration files, or documentation
- `.gitignore` SHALL exclude files containing secrets (`.env`, `secrets.toml`, etc.)
- Pre-commit hooks SHALL scan for accidentally committed secrets

### Environment Variables

- Secrets SHALL be provided via environment variables in production
- Development environments MAY use `.env` files with `python-dotenv`
- `.env` files SHALL be in `.gitignore` and SHALL NOT be committed
- Environment variable names SHALL use UPPER_SNAKE_CASE

### Secret Management Tools

- Production deployments SHALL use proper secret management systems:
  - Cloud provider secret managers (AWS Secrets Manager, Azure Key Vault, GCP Secret Manager)
  - HashiCorp Vault
  - Kubernetes secrets
- Development MAY use `.env` files with `python-dotenv` for convenience

### Input Validation

- All secrets and credentials SHALL be validated before use
- Secrets SHALL be checked for minimum length and complexity requirements
- Invalid secrets SHALL be rejected with clear error messages (without exposing the secret)

## Rationale

Proper secrets management provides:

- **Security**: Prevents unauthorized access to systems and data
- **Compliance**: Meets security standards and regulations
- **Audit Trail**: Secret management systems provide audit logs
- **Rotation**: Easier to rotate secrets when managed properly
- **Accident Prevention**: Prevents accidental exposure in version control
- **Best Practices**: Industry-standard security practices

## Implementation

### Using Environment Variables

```python
import os
from typing import Optional

def get_database_password() -> str:
    """Get database password from environment."""
    password = os.getenv("DATABASE_PASSWORD")
    if not password:
        raise ValueError("DATABASE_PASSWORD environment variable not set")
    return password

def get_api_key() -> Optional[str]:
    """Get optional API key from environment."""
    return os.getenv("API_KEY")  # Returns None if not set
```

### Using python-dotenv for Development

```python
# .env file (in .gitignore)
DATABASE_PASSWORD=secret_password_123
API_KEY=sk_test_1234567890

# app/config.py
from dotenv import load_dotenv
import os

# Load .env file in development
load_dotenv()  # Only loads if .env exists

def get_config() -> dict:
    """Load configuration from environment."""
    return {
        "database_password": os.getenv("DATABASE_PASSWORD"),
        "api_key": os.getenv("API_KEY"),
    }
```

### .gitignore Configuration

```gitignore
# Secrets and credentials
.env
.env.local
.env.*.local
secrets.toml
*.key
*.pem
*.p12
credentials.json
```

### Pre-commit Secret Scanning

```yaml
# .pre-commit-config.yaml
repos:
  - repo: https://github.com/Yelp/detect-secrets
    rev: v1.4.0
    hooks:
      - id: detect-secrets
        args: ['--baseline', '.secrets.baseline']
```

### Validating Secrets

```python
import re
from typing import Optional

def validate_password(password: str) -> None:
    """Validate password meets requirements."""
    if len(password) < 12:
        raise ValueError("Password must be at least 12 characters")
    if not re.search(r'[A-Z]', password):
        raise ValueError("Password must contain uppercase letter")
    if not re.search(r'[a-z]', password):
        raise ValueError("Password must contain lowercase letter")
    if not re.search(r'\d', password):
        raise ValueError("Password must contain digit")

def get_validated_password() -> str:
    """Get and validate database password."""
    password = os.getenv("DATABASE_PASSWORD")
    if not password:
        raise ValueError("DATABASE_PASSWORD not set")
    validate_password(password)
    return password
```

### Using Secret Management Services

```python
# AWS Secrets Manager example
import boto3
from botocore.exceptions import ClientError

def get_secret_from_aws(secret_name: str) -> dict:
    """Get secret from AWS Secrets Manager."""
    client = boto3.client('secretsmanager')
    try:
        response = client.get_secret_value(SecretId=secret_name)
        return json.loads(response['SecretString'])
    except ClientError as e:
        raise ValueError(f"Failed to retrieve secret: {e}")
```

### Error Messages Without Exposure

```python
# Bad: Exposes secret in error message
def connect_database(password: str) -> None:
    if password != correct_password:
        raise ValueError(f"Invalid password: {password}")  # DON'T DO THIS

# Good: Generic error message
def connect_database(password: str) -> None:
    if password != correct_password:
        raise ValueError("Invalid credentials")  # Doesn't expose secret
```

## Integration

This rule works in conjunction with:

- `python/toml-config.md` - Configuration files (secrets not in config files)
- `python/environment-variables.md` - Environment variable patterns
- `python/input-validation.md` - Validating secret inputs
- `python/pre-commit-hooks.md` - Secret scanning in pre-commit
