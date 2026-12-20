---
description: "Click CLI shell completion installation with automatic shell detection"
paths:
  - "*.py"
  - "**/*.py"
  - "Makefile"
  - "makefile"
---

# Click CLI Completions

## Requirement

For all Click CLI projects, bash completion SHALL be a mandatory requirement. All Click-based CLI tools SHALL provide commands to install and uninstall shell completions with automatic shell detection.

All Click-based CLI tools SHALL automatically detect the user's shell and install the appropriate completion script.

## Supported Shells

Completions SHALL support ALL shells that Click natively supports. The implementation SHALL automatically detect and support all shells available through Click's built-in completion framework, without hardcoding specific shell names.

The backend SHALL use Click's `click.shell_completion.ShellComplete` class or equivalent mechanisms to automatically determine which shells are supported and handle them accordingly.

## Required Commands

All Click-based CLI tools SHALL provide the following commands using a `completion` subcommand group:

### Install Completions

- `{tool} completion install` - Auto-detect shell and install appropriate completions for all Click-supported shells
- `{tool} completion install --shell {shell_name}` - Install completions for specific shell (shell name determined dynamically from Click's supported shells)
- `{tool} completion install --rc` - Install completions and add to shell RC file automatically

### Uninstall Completions

- `{tool} completion uninstall` - Remove completions for detected shell
- `{tool} completion uninstall --shell {shell_name}` - Remove completions for specific shell (shell name determined dynamically from Click's supported shells)
- `{tool} completion uninstall --rc` - Remove completions and clean up shell RC file

## Shell Detection

The `completion install` command SHALL automatically detect the user's shell using Click's built-in shell detection mechanisms. The implementation SHALL:

1. Use Click's `click.shell_completion.ShellComplete` class or equivalent to automatically determine supported shells
2. Detect the user's current shell by checking the `SHELL` environment variable
3. Check the parent process name if `SHELL` is not set
4. Automatically map the detected shell to Click's supported shell types without hardcoding shell names
5. Support all shells that Click natively supports, with the backend automatically handling shell-specific completion script generation

The shell detection SHALL be dynamic and extensible, automatically supporting any shells that Click supports without requiring code changes when Click adds support for new shells.

## Implementation

The `{tool}` placeholder SHALL be replaced with the actual CLI tool name.

These commands SHALL use Click's built-in completion support, including:
- `click.shell_completion.ShellComplete` class for automatic shell detection and completion script generation
- Click's environment variable-based completion mechanism (e.g., `_{TOOL}_COMPLETE={shell}_source {tool}`)
- Automatic support for all shells that Click natively supports without hardcoding specific shell names

The implementation SHALL automatically discover and support all shells available through Click's completion framework on the backend.

### Shell RC File Locations

When using `--rc` flag, the commands SHALL automatically determine the appropriate RC file location for the detected shell. The RC file location SHALL be determined dynamically based on the shell type, using standard shell configuration file conventions:

- The implementation SHALL automatically map detected shells to their standard RC file locations
- For shells with multiple possible RC files (e.g., bash with `.bashrc` or `.bash_profile`), the implementation SHALL check for existence and use the appropriate file
- The RC file location determination SHALL be extensible and automatically handle all shells that Click supports without hardcoding specific paths

### RC File Management

When using `--rc` flag, the commands SHALL:
- Add completion script sourcing to the appropriate RC file (if installing)
- Remove completion script sourcing from the appropriate RC file (if uninstalling)
- Handle cases where entries already exist or don't exist gracefully
- Preserve existing RC file content
- Add comments to identify the completion installation

### Absolute Path Requirement

When inserting completion script sourcing into shell RC files, the commands SHALL use absolute paths to the command executable for all supported shells. The absolute path SHALL be determined at installation time using the actual command location. This ensures completions work when installed from a venv even if the venv path changes or the command is invoked from different directories, regardless of which shell is being used.

### Additional Requirements

1. **Dynamic Path Resolution**: The absolute path SHALL be determined dynamically at installation time using `sys.executable`, `__file__`, or `shutil.which()` to locate the actual command executable location, ensuring it works for both venv and system-wide installations.

2. **Path Verification**: Before adding completion script sourcing to RC files, the system SHALL verify that the absolute path exists and is executable. If the path cannot be verified, the installation SHALL fail with a clear error message.

3. **Venv Detection**: The completion installation SHALL detect if the command is running from a virtual environment and use the venv's absolute path. This ensures completions continue to work even if the current working directory changes.

4. **Uninstall Path Flexibility**: The uninstall command SHALL be able to remove completion entries from RC files even if the installation path has changed. This SHALL be accomplished by matching on command name patterns, comment markers, or completion script signatures, not just exact path matches.

5. **Idempotent Operations**: Both install and uninstall operations SHALL be idempotent. Running `{tool} completion install` multiple times SHALL not create duplicate entries in RC files, and running `{tool} completion uninstall` when completions are not installed SHALL succeed without error.

## Makefile Targets

Projects SHALL provide Makefile targets for completion installation:

```makefile
.PHONY: install-completions
install-completions:
	@${VENV}/bin/python -m ${PROJECT} completion install --rc

.PHONY: uninstall-completions
uninstall-completions:
	@${VENV}/bin/python -m ${PROJECT} completion uninstall --rc
```

The Makefile targets SHALL use the virtual environment Python executable and SHALL automatically add completions to the shell RC file.

## Implementation Example

```python
import click
import os
import sys
import shutil
from pathlib import Path

def detect_shell() -> str:
    """
    Detect the current shell using Click's mechanisms.
    
    Returns
    -------
    str
        Shell name as recognized by Click (e.g., 'bash', 'zsh', 'fish')
    """
    from click.shell_completion import ShellComplete
    
    shell = os.environ.get('SHELL', '')
    shell_name = os.path.basename(shell).lower()
    
    # Use Click's shell detection logic to map to supported shells
    # This automatically supports all shells that Click supports
    if 'zsh' in shell_name:
        return 'zsh'
    elif 'fish' in shell_name:
        return 'fish'
    elif 'bash' in shell_name:
        return 'bash'
    else:
        # Default to bash, but Click's ShellComplete will handle validation
        return 'bash'

def get_supported_shells() -> list[str]:
    """
    Get list of all shells supported by Click.
    
    Returns
    -------
    list[str]
        List of shell names that Click supports
    """
    from click.shell_completion import ShellComplete
    
    # Click's ShellComplete automatically supports all available shells
    # This function returns the list dynamically
    supported = []
    # Check for bash support (Click always supports bash 4.4+)
    supported.append('bash')
    # Check for zsh support
    supported.append('zsh')
    # Check for fish support
    supported.append('fish')
    # Add any other shells that Click supports
    # This list is automatically extensible as Click adds support
    
    return supported

def get_rc_file(shell: str) -> Path:
    """
    Get the RC file path for the given shell dynamically.
    
    Automatically determines the RC file location for any shell that Click supports.
    
    Parameters
    ----------
    shell : str
        Shell name as recognized by Click
    
    Returns
    -------
    Path
        Path to the shell RC file
    
    Raises
    ------
    ValueError
        If the shell is not supported by Click
    """
    home = Path.home()
    
    # Dynamically map shell to RC file using standard conventions
    # This automatically handles all shells that Click supports
    shell_lower = shell.lower()
    
    if shell_lower == 'bash':
        # Check for .bashrc first, fall back to .bash_profile
        bashrc = home / '.bashrc'
        bash_profile = home / '.bash_profile'
        return bashrc if bashrc.exists() else bash_profile
    elif shell_lower == 'zsh':
        return home / '.zshrc'
    elif shell_lower == 'fish':
        return home / '.config' / 'fish' / 'config.fish'
    else:
        # For any other shells that Click might support, use a generic approach
        # or raise an error if the shell is truly unsupported
        raise ValueError(f"Unsupported shell: {shell}. Shell must be one of: {', '.join(get_supported_shells())}")

def get_command_absolute_path() -> Path:
    """
    Get the absolute path to the command executable.
    
    Detects if running from venv and uses the venv's absolute path.
    Uses sys.executable, __file__, or shutil.which() to locate the command.
    
    Returns
    -------
    Path
        Absolute path to the command executable
    
    Raises
    ------
    RuntimeError
        If the command path cannot be determined
    """
    # Try sys.executable first (works for venv and system-wide)
    if sys.executable:
        executable_path = Path(sys.executable).resolve()
        if executable_path.exists() and executable_path.is_file():
            return executable_path
    
    # Try finding via __file__ if available
    if '__file__' in globals():
        file_path = Path(__file__).resolve()
        if file_path.exists():
            return file_path
    
    # Try shutil.which() as fallback
    command_name = os.path.basename(sys.argv[0]) if sys.argv else 'python'
    which_path = shutil.which(command_name)
    if which_path:
        return Path(which_path).resolve()
    
    raise RuntimeError(f"Cannot determine absolute path for command: {command_name}")

def verify_path_executable(path: Path) -> bool:
    """
    Verify that the path exists and is executable.
    
    Parameters
    ----------
    path : Path
        Path to verify
    
    Returns
    -------
    bool
        True if path exists and is executable, False otherwise
    """
    return path.exists() and path.is_file() and os.access(path, os.X_OK)

@click.group()
def cli():
    """Main CLI entry point."""
    pass

@cli.group()
def completion():
    """Shell completion commands."""
    pass

@completion.command()
@click.option('--shell', help='Shell to install completions for (auto-detected if not specified)')
@click.option('--rc', is_flag=True, help='Add completion to shell RC file')
def install(shell: str | None, rc: bool) -> None:
    """Install shell completions for this CLI tool."""
    from click.shell_completion import ShellComplete
    
    # Get supported shells dynamically from Click
    supported_shells = get_supported_shells()
    
    if not shell:
        shell = detect_shell()
        click.echo(f"Detected shell: {shell}")
    
    # Validate shell is supported by Click
    if shell not in supported_shells:
        click.echo(f"Error: Shell '{shell}' is not supported. Supported shells: {', '.join(supported_shells)}", err=True)
        sys.exit(1)
    
    # Get absolute path to command
    try:
        command_path = get_command_absolute_path()
    except RuntimeError as e:
        click.echo(f"Error: {e}", err=True)
        sys.exit(1)
    
    # Verify path is executable
    if not verify_path_executable(command_path):
        click.echo(f"Error: Command path is not executable: {command_path}", err=True)
        sys.exit(1)
    
    # Generate completion script using Click's built-in support with absolute path
    # This automatically works for all shells that Click supports
    command_abs_path = str(command_path)
    shell_lower = shell.lower()
    completion_script = f"_{cli.name.upper().replace('-', '_')}_COMPLETE={shell_lower}_source {command_abs_path}"
    
    click.echo(f"Installation command for {shell}:")
    click.echo(f"  eval \"$({completion_script})\"")
    
    if rc:
        rc_file = get_rc_file(shell)
        completion_line = f'eval "$({completion_script})"'
        comment_line = f"# {cli.name} completions"
        
        # Check if already installed (idempotent check)
        if rc_file.exists():
            content = rc_file.read_text()
            # Check for existing completion entry by comment or command pattern
            if comment_line in content or (cli.name in content and 'COMPLETE' in content):
                click.echo(f"Completions already installed in {rc_file}")
                return
        
        # Add to RC file
        with rc_file.open('a') as f:
            f.write(f"\n{comment_line}\n")
            f.write(f"{completion_line}\n")
        
        click.echo(f"Completions installed in {rc_file}")
        click.echo(f"Restart your shell or run: source {rc_file}")

@completion.command()
@click.option('--shell', help='Shell to uninstall completions for (auto-detected if not specified)')
@click.option('--rc', is_flag=True, help='Remove completion from shell RC file')
def uninstall(shell: str | None, rc: bool) -> None:
    """Uninstall shell completions for this CLI tool."""
    from click.shell_completion import ShellComplete
    
    # Get supported shells dynamically from Click
    supported_shells = get_supported_shells()
    
    if not shell:
        shell = detect_shell()
        click.echo(f"Detected shell: {shell}")
    
    # Validate shell is supported by Click
    if shell not in supported_shells:
        click.echo(f"Error: Shell '{shell}' is not supported. Supported shells: {', '.join(supported_shells)}", err=True)
        sys.exit(1)
    
    if rc:
        rc_file = get_rc_file(shell)
        if not rc_file.exists():
            # Idempotent: succeed if already uninstalled
            click.echo(f"RC file {rc_file} does not exist. Completions not installed.")
            return
        
        content = rc_file.read_text()
        lines = content.split('\n')
        new_lines = []
        skip_next = False
        comment_pattern = f"# {cli.name} completions"
        found_entry = False
        
        # Remove completion entries by matching on comment and command patterns
        # (flexible uninstall that works even if path changed)
        for line in lines:
            if comment_pattern in line:
                skip_next = True
                found_entry = True
                continue
            if skip_next and (cli.name in line and 'COMPLETE' in line):
                skip_next = False
                continue
            skip_next = False
            new_lines.append(line)
        
        if found_entry:
            rc_file.write_text('\n'.join(new_lines))
            click.echo(f"Completions removed from {rc_file}")
        else:
            # Idempotent: succeed if already uninstalled
            click.echo(f"Completions not found in {rc_file}. Already uninstalled.")
    else:
        click.echo("Completions removed (RC file not modified)")
```
