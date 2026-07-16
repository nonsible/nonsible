# Security Policy

## Reporting a vulnerability

Please do not open a public issue for suspected security vulnerabilities.

Instead, contact the maintainer privately and include:

- a short description of the issue
- affected versions or commit range
- reproduction steps if possible
- expected impact

If you do not yet have a private contact channel configured for the project, set one up before advertising Nonsible for production use.

## Scope

Security-relevant areas include:

- SSH connection handling
- host key verification behavior
- sudo password handling
- task execution and command quoting
- GitHub Action behavior

## Current posture

Nonsible is still evolving. Review changes carefully before using it in sensitive environments, especially where host key verification, privileged commands, or secret material are involved.

SSH and SCP use `StrictHostKeyChecking=yes`. Populate `known_hosts` before automation runs, avoid storing `sudo_password` in versioned YAML whenever passwordless sudo or an external secret source is available, and keep GitHub Action inputs out of inline shell interpolation.
