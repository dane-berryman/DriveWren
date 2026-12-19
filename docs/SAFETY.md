# Safety boundaries

The GUI refuses root. The reader accepts only health and verify with fixed arguments through pkexec using the system administrator policy. No setuid bit or persistent policy grant is needed. Install only into a trusted root-owned path. No raw disk content is returned. Review the helper and dependencies before production use.

The reader repeats lsblk discovery, rejects missing or duplicate IDs and checks name, capacity and kernel disk generation. It checks major/minor and BLKGETDISKSEQ on the open descriptor. It reads that descriptor only and passes its procfs reference to smartctl. This unusual path and USB passthrough require hardware qualification. Some bridges reuse serial numbers across disks. Do not rely on their histories without independently verifying identity.

Mounted filesystems, swap mountpoints, nested device types such as LVM, RAID and encryption, and sysfs holders inform the activity warning. This is advisory and does not cover every namespace or inactive signature. All writes are prohibited across all drives, including the system disk, independently of that warning. No automatic repairs, formatting, erase, TRIM or SMART setting changes are requested.

The [badblocks manual](https://man7.org/linux/man-pages/man8/badblocks.8.html) describes the read-write pattern test. A power cut before restoration could leave test data on disk. A direct same-data rewrite could also tear a write. Neither provides verified recovery here. SSD controllers remap logical addresses. A rewrite consumes endurance and cannot guarantee refreshing every NAND cell or restore endurance.

Before adding writes, require an independent backup confirmation, verified offline exclusive ownership, system and holder rejection, external durable recovery records and power-loss tests. Destructive testing also needs separate opt-in and typed hardware identity. Neither mode exists in the backend.

Stop waits for the current operation. Dismiss any pending authentication dialog. Kernel I/O may stall. The first failed read ends the scan and identifies the affected chunk, without estimating a total bad-sector count. After a crash a surviving initial record remains incomplete with unknown progress, and missing PDFs are regenerated at startup. Files are renamed atomically without a power-loss durability guarantee.

## Module navigation

Version 0.1.0 opens at Home. The shared toolbar provides reports, history, layout settings and About. A running job locks Home and a second launch presents the existing operation. No operation restarts automatically.

Flash Capacity Tester is disabled and has no device picker or backend. Version 0.2.0 is a provisional target only. Before enabling it, verify that every entry shows a blocking permanent-data-loss warning before device selection, with Go Back and an initially unchecked acknowledgement controlling Continue. Never persist that acknowledgement. It grants no permission to write. Require a fresh device-specific confirmation immediately before a destructive test, revalidate hardware identity and reject active devices. Provide Home with the same operation lock and keep tester settings separate.
