# Storage | Big disks without surprises

Choose a named pool in Settings, for example **Fast SSD** or **Archive HDD**. The user approves a folder once. Agents see pool IDs and budgets, not host paths. A small agent VM may live entirely on a hard drive. That is a product feature, not permission to move this project's files.

## What the selector means

| Label | Meaning |
|---|---|
| Guest memory | RAM assigned at boot. Show measured host overhead and memory pressure separately. A disk does not replace RAM. |
| Disk limit | Maximum logical size visible to the guest. A sparse image grows toward it. Never call it infinite. |
| On disk | Physical allocation including machine-specific deltas, retained snapshots and staging. Count shared base images once per pool. |
| Free now | Real free bytes on the verified volume, minus reserve, outstanding commitments and temporary requirements. Recheck at each change. |

Default to conservative admission even on growable disks. A sparse 16 GiB disk may start small but can still require its entire remaining capacity. Reserve the unallocated commitment plus metadata, media, update and recovery headroom. Do not double-count existing allocation. Reject an unattended job if the filesystem cannot enforce the approved cap. Account separately for snapshots and clones; disable them until measured. Never rely on free-space polling as a hard quota.

## Implementation decisions

- Use qcow2 growth for QEMU where validated, or the native driver's supported sparse format. Verify large-file support, locking, sparse allocation, flush durability, access rights and volume identity. Benchmark HDD and SSD separately. Do not assume compression or discard returns space. [10][64]
- Cache immutable verified media by digest. Create a private writable disk, firmware state, credentials and logs per VM. Enforce pool ceilings across concurrent reservations, including stopped machines. Show scratch and installation peaks in the plan.
- Check stable volume identity, not only a path. Missing drive → **Reconnect drive**. Never recreate the same path on a different volume. Under pressure stop new allocation, pause transfers, preserve shutdown reserve and use driver-specific safe pause or stop. Never silently delete or force-stop.
- Move only while stopped. Reserve target space, copy preserving sparse layout and all activation state, verify integrity, switch catalog atomically, test reopen and retain source until confirmed. Recover interrupted copies from the journal. Grow disk offline, then separately grow supported guest partitions and filesystems with consent. No automatic shrinking.
- Default **Keep** for personal data. Offer a clearly marked temporary profile with explicit expiry and deletion rules. A failed stop blocks deletion. Provide export and retention choices before uninstall, including key dependencies. Do not promise physical secure erasure from a filesystem delete.
