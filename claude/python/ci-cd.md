---
description: "Python CI/CD Requirements"
paths:
  - "*.py"
  - "**/*.py"
---

# Python CI/CD Requirements

## Requirement

All Python projects SHALL have CI/CD pipelines that run standard quality checks and tests.

### Standard CI/CD Steps

- SHALL run linting (ruff)
- SHALL run type checking (mypy)
- SHALL run tests (pytest)
- SHALL run test coverage checks
- SHALL build documentation (if applicable)
- SHALL check for security vulnerabilities

### CI/CD Platforms

- Projects SHALL use GitHub Actions, GitLab CI, or similar CI/CD platform
- CI/CD configuration SHALL be version controlled
- CI/CD SHALL run on all pull requests and pushes to main branch

### Artifact Management

- CI/CD SHALL build and publish artifacts when appropriate
- CI/CD SHALL publish packages to PyPI or package registry when applicable
- CI/CD SHALL generate and store test coverage reports

## Rationale

CI/CD pipelines provide:

- **Quality Assurance**: Automated quality checks on every change
- **Early Detection**: Catches issues before they reach production
- **Consistency**: Same checks run for all developers
- **Documentation**: CI/CD serves as documentation of build process
- **Automation**: Reduces manual work and human error
- **Confidence**: Ensures code is ready for deployment

## Implementation

### GitHub Actions Example

```yaml
# .github/workflows/ci.yml
name: CI

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main, develop]

jobs:
  test:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        python-version: ["3.10", "3.11", "3.12"]
    
    steps:
      - uses: actions/checkout@v3
      
      - name: Set up Python
        uses: actions/setup-python@v4
        with:
          python-version: ${{ matrix.python-version }}
      
      - name: Install dependencies
        run: |
          pip install -e ".[dev]"
      
      - name: Lint with ruff
        run: |
          ruff check .
          ruff format --check .
      
      - name: Type check with mypy
        run: |
          mypy .
      
      - name: Run tests
        run: |
          pytest
      
      - name: Check coverage
        run: |
          coverage run -m pytest
          coverage report --fail-under=80
      
      - name: Upload coverage
        uses: codecov/codecov-action@v3
        with:
          files: ./coverage.xml

  security:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Set up Python
        uses: actions/setup-python@v4
        with:
          python-version: '3.11'
      
      - name: Install dependencies
        run: |
          pip install safety
      
      - name: Check for security vulnerabilities
        run: |
          safety check
```

### GitLab CI Example

```yaml
# .gitlab-ci.yml
stages:
  - lint
  - test
  - security

variables:
  PIP_CACHE_DIR: "$CI_PROJECT_DIR/.cache/pip"

lint:
  stage: lint
  image: python:3.11
  script:
    - pip install ruff mypy
    - ruff check .
    - ruff format --check .
    - mypy .
  only:
    - merge_requests
    - main

test:
  stage: test
  image: python:3.11
  script:
    - pip install -e ".[dev]"
    - pytest --cov --cov-report=xml
    - coverage report --fail-under=80
  coverage: '/TOTAL.*\s+(\d+%)$/'
  artifacts:
    reports:
      coverage_report:
        coverage_format: cobertura
        path: coverage.xml

security:
  stage: security
  image: python:3.11
  script:
    - pip install safety
    - safety check
```

### Building and Publishing

```yaml
# .github/workflows/publish.yml
name: Publish

on:
  release:
    types: [created]

jobs:
  publish:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Set up Python
        uses: actions/setup-python@v4
        with:
          python-version: '3.11'
      
      - name: Install build tools
        run: |
          pip install build twine
      
      - name: Build package
        run: |
          python -m build
      
      - name: Publish to PyPI
        env:
          TWINE_USERNAME: __token__
          TWINE_PASSWORD: ${{ secrets.PYPI_API_TOKEN }}
        run: |
          twine upload dist/*
```

### Documentation Builds

```yaml
# .github/workflows/docs.yml
name: Documentation

on:
  push:
    branches: [main]

jobs:
  docs:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Set up Python
        uses: actions/setup-python@v4
        with:
          python-version: '3.11'
      
      - name: Install dependencies
        run: |
          pip install sphinx sphinx-rtd-theme
          pip install -e .
      
      - name: Build documentation
        run: |
          cd docs
          make html
      
      - name: Deploy to GitHub Pages
        uses: peaceiris/actions-gh-pages@v3
        with:
          github_token: ${{ secrets.GITHUB_TOKEN }}
          publish_dir: ./docs/_build/html
```

## Integration

This rule works in conjunction with:

- `python/pre-commit-hooks.md` - Local hooks mirror CI/CD checks
- `python/testing-framework.md` - Running tests in CI/CD
- `python/test-coverage.md` - Coverage checks in CI/CD
- `python/api-documentation.md` - Documentation builds
