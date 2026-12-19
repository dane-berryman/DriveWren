# Architecture

The gtk4-rs interface uses the system theme and a GLib timer to receive worker events. lsblk JSON supplies discovery and the dependency tree. WWN takes precedence over model plus serial. Missing stable identifiers disable starting. The practice drive uses generated zeroes and never invokes pkexec.

The reader emits SMART JSON, byte counters, errors and an explicit completion marker. Reads use aligned 1 MiB buffers with O_DIRECT. Closing the control pipe requests cancellation. SMART uses smartctl JSON under timeout. A single tool covers ATA and NVMe without adding hdparm or nvme-cli configuration commands. UDisks2 could provide hotplug events in a later release. Manual rescanning keeps this version independent of a storage daemon.

The worker saves one JSON .run record per attempt under XDG_DATA_HOME/drivewren (normally ~/.local/share/drivewren), plus logs and Cairo PDF snapshots. Dates use local calendar arithmetic with end-of-month clamping. Malformed history files are skipped. Back up this folder separately. History is editable by the user and has no authenticity guarantee.
