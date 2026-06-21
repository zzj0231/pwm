# pwm-sync

Future sync layer.

The sync layer must only transfer encrypted vault data.

Planned direction:

- Phase 1: manually sync the encrypted vault file.
- Phase 2: sync through cloud drive or WebDAV.
- Phase 3: introduce a self-hosted sync service.
- Phase 4: support conflict detection and merge.

The sync service must never receive the master password or decrypted secrets.
