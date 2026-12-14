kind: Fix
---
**Portfolio workflow: a 403 from Microsoft's apt repositories no longer fails the protoc install.** On GitHub-hosted Linux runners the sources naming `packages.microsoft.com` are removed before `apt-get update`. Callers get it by moving their pin.
