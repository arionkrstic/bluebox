//! Read-only, bounded host measurements. No guest or process-tree discovery.
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResourcePair {
    /// This Bluebox process only. No managed guest is currently available.
    pub bluebox: Option<f64>,
    /// Inclusive system counter, not "system minus Bluebox." Do not add the traces.
    pub system: Option<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResourceSample {
    pub captured_at: SystemTime,
    /// Busy percentage of the host's total CPU capacity, not one core.
    pub cpu: ResourcePair,
    /// Process resident set / host total minus available, in bytes.
    pub memory: ResourcePair,
    /// Storage I/O charged to this process / driver-backed whole leaf device I/O, in bytes/s.
    pub disk: ResourcePair,
    /// Process attribution unavailable / RX + TX on driver-backed interfaces (no overlays or loopback), in bytes/s.
    pub network: ResourcePair,
}
impl ResourceSample {
    fn unavailable(captured_at: SystemTime) -> Self {
        Self {
            captured_at,
            cpu: ResourcePair::default(),
            memory: ResourcePair::default(),
            disk: ResourcePair::default(),
            network: ResourcePair::default(),
        }
    }
}

/// Bounded and read-only: constructing/resetting this collector performs no I/O.
/// Only sample() reads counters. It does not retain samples apart from one rate baseline.
#[derive(Debug, Default)]
pub struct ResourcesCollector {
    #[cfg(target_os = "linux")]
    prev: Option<(std::time::Instant, SystemTime, linux::Raw)>,
}
pub type Collector = ResourcesCollector;
impl ResourcesCollector {
    /// Forget the baseline on pause, hide, suspend or resumption. No pre-session rates.
    pub fn reset(&mut self) {
        #[cfg(target_os = "linux")]
        {
            self.prev = None;
        }
    }
    pub fn sample(&mut self) -> ResourceSample {
        #[cfg(target_os = "linux")]
        {
            let raw = linux::read(std::path::Path::new("/proc"), std::path::Path::new("/sys"));
            self.advance(raw, std::time::Instant::now(), SystemTime::now())
        }
        #[cfg(not(target_os = "linux"))]
        {
            ResourceSample::unavailable(SystemTime::now())
        }
    }
    #[cfg(target_os = "linux")]
    fn advance(
        &mut self,
        raw: linux::Raw,
        end: std::time::Instant,
        wall: SystemTime,
    ) -> ResourceSample {
        let mut out = ResourceSample::unavailable(wall);
        out.memory = ResourcePair {
            bluebox: raw.rss.map(|x| x as f64),
            system: raw.used_mem.map(|x| x as f64),
        };
        // CLOCK_MONOTONIC can stop through suspend; the wall check prevents a stretched
        // interval masquerading as a one-second measurement after wake.
        let max_gap = std::time::Duration::from_secs(5);
        if let Some((start, old_wall, old)) = self.prev.as_ref()
            && let Some(dt) = end.checked_duration_since(*start)
            && !dt.is_zero()
            && dt <= max_gap
            && wall
                .duration_since(*old_wall)
                .is_ok_and(|gap| gap <= max_gap)
        {
            linux::rates(&mut out, old, &raw, dt.as_secs_f64());
        }
        self.prev = Some((end, wall, raw));
        out
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::ResourceSample;
    use std::{
        fs::{self, File},
        io::{BufRead, BufReader, Read},
        path::Path,
    };

    const MAX_DISK_ROWS: usize = 2048;
    const MAX_NET_ROWS: usize = 256;
    const MAX_MEMBERS: usize = 128;
    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub(super) struct Duplex(pub(super) u64, pub(super) u64);
    #[derive(Debug)]
    pub(super) struct Device(
        pub(super) u32,
        pub(super) u32,
        pub(super) u64,
        pub(super) Duplex,
    );
    #[derive(Debug, PartialEq, Eq)]
    pub(super) struct HostCpu(pub(super) [u64; 8]);
    #[derive(Debug, Default)]
    pub(super) struct Raw {
        pub(super) cpu: Option<HostCpu>,
        pub(super) online: Option<String>,
        pub(super) process_cpu: Option<u64>,
        pub(super) rss: Option<u64>,
        pub(super) used_mem: Option<u64>,
        pub(super) process_disk: Option<Duplex>,
        pub(super) disk: Option<Vec<Device>>,
        pub(super) net: Option<Vec<Device>>,
    }

    fn small(path: &Path, limit: usize) -> Option<String> {
        let file = File::open(path).ok()?;
        let mut text = String::new();
        file.take(limit as u64 + 1).read_to_string(&mut text).ok()?;
        (text.len() <= limit).then_some(text)
    }
    fn cpu_snapshot(stat: &Path, online: &Path) -> Option<(HostCpu, String)> {
        let mut reader = BufReader::new(File::open(stat).ok()?.take(262144));
        let mut line = String::new();
        (&mut reader).take(1025).read_line(&mut line).ok()?;
        if !line.ends_with('\n') || line.len() > 1024 {
            return None;
        }
        let aggregate = parse_cpu_line(&line)?;
        if let Some(mask) = small(online, 4096) {
            let trimmed = mask.trim();
            let mut previous = None;
            let valid = trimmed.split(',').all(|part| {
                let (start, end) = part.split_once('-').unwrap_or((part, part));
                let Some((a, b)) = start.parse::<u32>().ok().zip(end.parse::<u32>().ok()) else {
                    return false;
                };
                let valid = a <= b && previous.is_none_or(|prior| prior < a);
                previous = Some(b);
                valid
            });
            if valid {
                return Some((aggregate, trimmed.to_owned()));
            }
        }
        // Some sandboxes mask /sys even though real procfs aggregate CPU data is
        // available. Use bounded, sorted CPU IDs from this same stat snapshot.
        // Do not scan process directories or read a giant interrupt-counter tail.
        let mut signature = String::from("proc:");
        let mut previous = None;
        for _ in 0..=2048 {
            line.clear();
            if (&mut reader).take(1025).read_line(&mut line).ok()? == 0 {
                return None;
            }
            let label = line.split_ascii_whitespace().next()?;
            if matches!(
                label,
                "intr" | "ctxt" | "btime" | "processes" | "procs_running" | "softirq"
            ) {
                return previous.map(|_| (aggregate, signature));
            }
            if line.len() > 1024 || !line.ends_with('\n') {
                return None;
            }
            let core = label.strip_prefix("cpu")?;
            let num: u32 = core.parse().ok()?;
            if previous.is_some_and(|p| num <= p) {
                return None;
            }
            signature.push_str(core);
            signature.push(',');
            previous = Some(num);
        }
        None
    }
    pub(super) fn parse_cpu_line(line: &str) -> Option<HostCpu> {
        let mut fields = line.split_ascii_whitespace();
        if fields.next()? != "cpu" {
            return None;
        }
        let mut counts = [0; 8];
        for (idx, slot) in counts.iter_mut().enumerate() {
            match fields.next() {
                Some(value) => *slot = value.parse().ok()?,
                None if idx >= 4 => break,
                None => return None,
            }
        }
        // guest/guest_nice are already in user/nice ticks, not additional CPU time.
        Some(HostCpu(counts))
    }
    pub(super) fn parse_process_stat(text: &str) -> Option<u64> {
        // comm can contain spaces and even ')'; fields 14/15 exclude waited-for children.
        let mut fields = text.rsplit_once(')')?.1.split_ascii_whitespace();
        let user: u64 = fields.nth(11)?.parse().ok()?;
        user.checked_add(fields.next()?.parse().ok()?)
    }
    fn field<'a>(s: &'a str, key: &str) -> Option<&'a str> {
        let mut matches = s
            .lines()
            .filter_map(|line| line.split_once(':'))
            .filter(|(k, _)| *k == key)
            .map(|(_, v)| v.trim());
        let result = matches.next()?;
        matches.next().is_none().then_some(result)
    }
    pub(super) fn memory_kb(s: &str, key: &str) -> Option<u64> {
        let mut f = field(s, key)?.split_ascii_whitespace();
        let n: u64 = f.next()?.parse().ok()?;
        if f.next()? != "kB" || f.next().is_some() {
            return None;
        }
        n.checked_mul(1024)
    }
    pub(super) fn memory_used(s: &str) -> Option<u64> {
        memory_kb(s, "MemTotal")?.checked_sub(memory_kb(s, "MemAvailable")?)
    }
    pub(super) fn process_io(s: &str) -> Option<Duplex> {
        // Storage accounting, not rchar/wchar (which include cached and non-storage I/O).
        Some(Duplex(
            field(s, "read_bytes")?.parse().ok()?,
            field(s, "write_bytes")?.parse().ok()?,
        ))
    }

    pub(super) fn read(p: &Path, s: &Path) -> Raw {
        let (cpu, online) =
            cpu_snapshot(&p.join("stat"), &s.join("devices/system/cpu/online")).unzip();
        Raw {
            cpu,
            online,
            process_cpu: small(&p.join("self/stat"), 16384)
                .as_deref()
                .and_then(parse_process_stat),
            rss: small(&p.join("self/status"), 65536)
                .as_deref()
                .and_then(|v| memory_kb(v, "VmRSS")),
            used_mem: small(&p.join("meminfo"), 32768)
                .as_deref()
                .and_then(memory_used),
            process_disk: small(&p.join("self/io"), 4096)
                .as_deref()
                .and_then(process_io),
            disk: small(&p.join("diskstats"), 262144).and_then(|v| disk_devices(s, &v)),
            // /proc/self/net/dev is NOT a per-process traffic source. It represents a network namespace.
            net: small(&p.join("net/dev"), 65536).and_then(|v| net_devices(s, &v)),
        }
    }

    fn finish(mut members: Vec<Device>) -> Option<Vec<Device>> {
        if members.is_empty() {
            return None;
        }
        members.sort_unstable_by_key(|d| (d.0, d.1));
        if members
            .windows(2)
            .any(|v| (v[0].0, v[0].1) == (v[1].0, v[1].1))
        {
            return None;
        }
        Some(members)
    }
    fn exists(p: &Path) -> Option<bool> {
        p.try_exists().ok()
    }
    pub(super) fn disk_devices(s: &Path, txt: &str) -> Option<Vec<Device>> {
        let mut out = Vec::new();
        for (row, line) in txt.lines().enumerate() {
            if row >= MAX_DISK_ROWS {
                return None;
            }
            let mut f = line.split_ascii_whitespace();
            let major: u32 = f.next()?.parse().ok()?;
            let minor: u32 = f.next()?.parse().ok()?;
            let _name = f.next()?;
            let path = s.join(format!("dev/block/{major}:{minor}"));
            // Partitions and stacked I/O (e.g. an md/dm target plus its member disks) overlap.
            // Only count whole, driver-backed leaves. No loop/ram/virtual device guesswork.
            if !exists(&path)? {
                return None;
            }
            if exists(&path.join("partition"))? || !exists(&path.join("device"))? {
                continue;
            }
            if fs::read_dir(path.join("slaves"))
                .ok()?
                .next()
                .transpose()
                .ok()?
                .is_some()
            {
                continue;
            }
            if out.len() >= MAX_MEMBERS {
                return None;
            }
            // A recycled major/minor after device replacement isn't a continuous counter.
            let seq: u64 = small(&path.join("diskseq"), 48)?.trim().parse().ok()?;
            let reads: u64 = f.nth(2)?.parse().ok()?;
            let writes: u64 = f.nth(3)?.parse().ok()?;
            out.push(Device(major, minor, seq, Duplex(reads, writes)));
        }
        finish(out)
    }
    pub(super) fn net_devices(s: &Path, txt: &str) -> Option<Vec<Device>> {
        let mut out = Vec::new();
        let mut lines = txt.lines();
        if !lines.next()?.contains("Receive") || !lines.next()?.contains("bytes") {
            return None;
        }
        for (row, line) in lines.enumerate() {
            if row >= MAX_NET_ROWS {
                return None;
            }
            let (name, fields) = line.rsplit_once(':')?;
            let name = name.trim();
            // Use only a single path component; unusual kernel names remain unknown rather than resolving outside sysfs.
            if name.is_empty()
                || name.len() > 15
                || name == "."
                || name == ".."
                || name.contains('/')
            {
                return None;
            }
            let path = s.join("class/net").join(name);
            if !exists(&path)? {
                return None;
            }
            if !exists(&path.join("device"))? {
                continue;
            } // loopback, veth, VLAN, bridge, bond and tunnels are not physical traffic boundaries.
            let ifindex: u32 = small(&path.join("ifindex"), 32)?.trim().parse().ok()?;
            let iflink: u32 = small(&path.join("iflink"), 32)?.trim().parse().ok()?;
            if ifindex != iflink {
                continue;
            }
            // PF/VF hardware counters may overlap; do not add ambiguous SR-IOV paths together.
            if exists(&path.join("device/physfn"))? {
                return None;
            }
            let vf = path.join("device/sriov_numvfs");
            if exists(&vf)? && small(&vf, 32)?.trim().parse::<u64>().ok()? != 0 {
                return None;
            }
            if out.len() >= MAX_MEMBERS {
                return None;
            }
            let mut f = fields.split_ascii_whitespace();
            let rx: u64 = f.next()?.parse().ok()?;
            let tx: u64 = f.nth(7)?.parse().ok()?;
            out.push(Device(ifindex, ifindex, 0, Duplex(rx, tx)));
        }
        finish(out)
    }

    fn cpu_delta(prev: &HostCpu, now: &HostCpu) -> Option<(u128, u128)> {
        let (mut total, mut busy) = (0, 0);
        for (idx, (before, after)) in prev.0.iter().zip(now.0.iter()).enumerate() {
            let delta = u128::from(after.checked_sub(*before)?);
            total += delta;
            if !matches!(idx, 3 | 4) {
                busy += delta;
            } // idle and IO wait aren't executing CPU.
        }
        (total > 0).then_some((busy, total))
    }
    fn ratio(a: u128, b: u128) -> Option<f64> {
        (a <= b && b != 0).then(|| 100. * a as f64 / b as f64)
    }
    fn change(a: Duplex, b: Duplex) -> Option<u128> {
        Some(u128::from(b.0.checked_sub(a.0)?) + u128::from(b.1.checked_sub(a.1)?))
    }
    fn members(a: &[Device], b: &[Device]) -> Option<u128> {
        if a.is_empty() || a.len() != b.len() {
            return None;
        }
        let mut bytes = 0;
        for (x, y) in a.iter().zip(b) {
            if (x.0, x.1, x.2) != (y.0, y.1, y.2) {
                return None;
            }
            bytes += change(x.3, y.3)?;
        }
        Some(bytes)
    }
    pub(super) fn rates(out: &mut ResourceSample, old: &Raw, raw: &Raw, dt: f64) {
        if raw.online.is_some()
            && raw.online == old.online
            && let Some((busy, total)) = old
                .cpu
                .as_ref()
                .zip(raw.cpu.as_ref())
                .and_then(|(a, b)| cpu_delta(a, b))
        {
            out.cpu.system = ratio(busy, total);
            out.cpu.bluebox = old
                .process_cpu
                .zip(raw.process_cpu)
                .and_then(|(a, b)| b.checked_sub(a))
                // procfs files are not captured atomically. Drop impossible skew, do not clamp it.
                .filter(|&n| u128::from(n) <= busy)
                .and_then(|n| ratio(u128::from(n), total));
        }
        let rate = |v: u128| v as f64 / dt;
        out.disk.bluebox = old
            .process_disk
            .zip(raw.process_disk)
            .and_then(|(a, b)| change(a, b))
            .map(rate);
        // Kernel diskstats sectors are always 512 bytes, independent of logical block size.
        out.disk.system = old
            .disk
            .as_deref()
            .zip(raw.disk.as_deref())
            .and_then(|(a, b)| members(a, b))
            .map(|n| rate(n * 512));
        out.network.system = old
            .net
            .as_deref()
            .zip(raw.net.as_deref())
            .and_then(|(a, b)| members(a, b))
            .map(rate);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod kernel_fixtures {
    use super::*;
    use std::{
        fs,
        path::{Path, PathBuf},
        time::{Duration, Instant, SystemTime},
    };

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Fixture {
            // PID + per-process test counter; no random numbers, identifiers or external I/O.
            use std::sync::atomic::{AtomicUsize, Ordering};
            static N: AtomicUsize = AtomicUsize::new(0);
            let mut n = N.fetch_add(1, Ordering::Relaxed);
            let path = loop {
                let candidate = std::env::temp_dir().join(format!(
                    "bluebox-resource-fixture-{}-{n}",
                    std::process::id()
                ));
                match fs::create_dir(&candidate) {
                    Ok(()) => break candidate,
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                        n = N.fetch_add(1, Ordering::Relaxed)
                    }
                    Err(e) => panic!("fixture construction failed: {e}"),
                }
            };
            Fixture(path)
        }
        fn dir(&self, rel: &str) {
            fs::create_dir_all(self.0.join(rel)).unwrap();
        }
        fn write(&self, rel: &str, value: &str) {
            let target = self.0.join(rel);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, value).unwrap();
        }
        fn measure(&self, c: &mut ResourcesCollector, t: Instant, w: SystemTime) -> ResourceSample {
            let raw = linux::read(&self.0.join("proc"), &self.0.join("sys"));
            c.advance(raw, t, w)
        }
        fn disk_data(&self, read: u32, write: u32) {
            self.write("proc/diskstats",&format!("8 0 sdtest 10 0 {read} 0 12 0 {write} 0 0 0 0\n8 1 sdtest1 1 2 9999 4 5 6 9999 8 9 10 11\n253 0 dm-test 1 2 8888 4 5 6 8888 8 9 10 11\n7 0 looptest 1 2 7777 4 5 6 7777 8 9 10 11\n"));
        }
        fn net_data(&self, rx: u32, tx: u32) {
            let header = "Inter-|   Receive    | Transmit\n face |bytes packets errs drop fifo frame compressed multicast|bytes packets errs drop fifo colls carrier compressed\n";
            self.write("proc/net/dev",&format!("{header} eth0: {rx} 0 0 0 0 0 0 0 {tx} 0 0 0 0 0 0 0\n lo: 9000 0 0 0 0 0 0 0 9000 0 0 0 0 0 0 0\n br0: 8888 0 0 0 0 0 0 0 8888 0 0 0 0 0 0 0\n"));
        }
        fn setup(&self) {
            self.write("proc/stat", "cpu 2 0 0 20 0 0 0 0 12 1\n");
            self.write("sys/devices/system/cpu/online", "0-1\n");
            self.write(
                "proc/self/stat",
                "42 (own) S 1 2 3 4 5 6 7 8 9 10 12 2 40000 70000\n",
            );
            self.write("proc/self/status", "VmRSS: 9 kB\n");
            self.write("proc/self/io", "read_bytes: 2\nwrite_bytes: 8\n");
            self.write(
                "proc/meminfo",
                "MemTotal: 50 kB\nMemAvailable: 20 kB\nMemFree: 1 kB\n",
            );
            self.write("proc/unrelated/stat", "extra status must not be used");
            self.write(
                "proc/self/net/dev",
                "must NEVER attribute these namespace counters to a process",
            );
            for p in [
                "sys/dev/block/8:0/device",
                "sys/dev/block/8:0/slaves",
                "sys/dev/block/8:1",
                "sys/dev/block/253:0/device",
                "sys/dev/block/253:0/slaves/backing",
                "sys/dev/block/7:0",
                "sys/class/net/eth0/device",
                "sys/class/net/lo",
                "sys/class/net/br0",
            ] {
                self.dir(p);
            }
            self.write("sys/dev/block/8:0/diskseq", "7\n");
            self.write("sys/dev/block/8:1/partition", "1\n");
            self.write("sys/class/net/eth0/ifindex", "11\n");
            self.write("sys/class/net/eth0/iflink", "11\n");
            self.disk_data(50, 60);
            self.net_data(100, 150);
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn kernel_paths_and_dedup_scope_match_counter_contract() {
        let f = Fixture::new();
        f.setup();
        let t = Instant::now();
        let w = SystemTime::UNIX_EPOCH;
        let mut c = ResourcesCollector::default();
        let initial = f.measure(&mut c, t, w);
        assert_eq!(
            initial.memory,
            ResourcePair {
                bluebox: Some(9216.),
                system: Some(30720.)
            }
        );
        f.write("proc/stat", "cpu 22 0 0 80 0 0 0 0 10000 3000\n");
        f.write(
            "proc/self/stat",
            "42 (own) S 1 2 3 4 5 6 7 8 9 10 16 2 999999 999999\n",
        );
        f.write("proc/self/io", "read_bytes: 12\nwrite_bytes: 18\n");
        f.disk_data(55, 61);
        f.net_data(110, 190);
        let next = f.measure(
            &mut c,
            t + Duration::from_secs(2),
            w + Duration::from_secs(2),
        );
        assert_eq!(
            next.cpu,
            ResourcePair {
                bluebox: Some(5.),
                system: Some(25.)
            }
        );
        assert_eq!(
            next.disk,
            ResourcePair {
                bluebox: Some(10.),
                system: Some(1536.)
            }
        );
        assert_eq!(
            next.network,
            ResourcePair {
                bluebox: None,
                system: Some(25.)
            }
        );
        // Replug and ambiguous SR-IOV counters must not be credited as a throughput spike.
        f.write("sys/dev/block/8:0/diskseq", "8\n");
        f.write("sys/class/net/eth0/device/sriov_numvfs", "2\n");
        let third = f.measure(
            &mut c,
            t + Duration::from_secs(3),
            w + Duration::from_secs(3),
        );
        assert_eq!(third.disk.system, None);
        assert_eq!(third.network.system, None);
    }
    #[test]
    fn sleeping_stale_or_clock_reversed_samples_only_reseed_a_rate() {
        let f = Fixture::new();
        f.setup();
        let t = Instant::now();
        let w = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        for (elapsed, wall) in [(30, 130), (1, 150), (1, 99)] {
            let mut c = ResourcesCollector::default();
            f.measure(&mut c, t, w);
            let d = Duration::from_secs(elapsed);
            let w2 = SystemTime::UNIX_EPOCH + Duration::from_secs(wall);
            let res = f.measure(&mut c, t + d, w2);
            assert_eq!(res.disk, ResourcePair::default());
            assert_eq!(res.network, ResourcePair::default());
            assert_eq!(res.memory.bluebox, Some(9216.));
            let warm = f.measure(
                &mut c,
                t + d + Duration::from_secs(1),
                w2 + Duration::from_secs(1),
            );
            assert_eq!(warm.disk.bluebox, Some(0.));
        }
    }
    #[test]
    fn aggregate_cpu_survives_masked_sysfs_without_misreading_topology_changes() {
        let f = Fixture::new();
        f.setup();
        fs::remove_file(f.0.join("sys/devices/system/cpu/online")).unwrap();
        f.write(
            "proc/stat",
            "cpu 20 0 0 80\ncpu0 10 0 0 40\ncpu1 10 0 0 40\nintr 9999\n",
        );
        let mut c = ResourcesCollector::default();
        let t = Instant::now();
        let w = SystemTime::UNIX_EPOCH;
        f.measure(&mut c, t, w);
        f.write(
            "proc/stat",
            "cpu 24 0 0 96\ncpu0 12 0 0 48\ncpu1 12 0 0 48\nintr 9999\n",
        );
        assert_eq!(
            f.measure(&mut c, t + Duration::from_secs(1), w).cpu,
            ResourcePair {
                bluebox: Some(0.),
                system: Some(20.)
            }
        );
        // Same aggregate prefix, different CPU IDs; don't assume equal processor counts imply continuity.
        f.write(
            "proc/stat",
            "cpu 26 0 0 99\ncpu0 12 0 0 51\ncpu2 14 0 0 48\nintr 9999\n",
        );
        assert_eq!(
            f.measure(&mut c, t + Duration::from_secs(2), w).cpu,
            ResourcePair::default()
        );
    }
    #[test]
    fn missing_oversize_or_virtual_only_sources_do_not_fabricate_numbers() {
        let f = Fixture::new();
        f.setup();
        f.write("proc/self/status", &"x".repeat(65537)); // no partial numeric samples from oversize records
        f.write("proc/meminfo", "MemFree: 90 kB\n");
        f.write("proc/self/io", "wchar: 9000000\n");
        fs::remove_dir(f.0.join("sys/class/net/eth0/device")).unwrap();
        fs::remove_dir(f.0.join("sys/dev/block/8:0/device")).unwrap();
        let mut c = ResourcesCollector::default();
        let t = Instant::now();
        let w = SystemTime::UNIX_EPOCH;
        f.measure(&mut c, t, w);
        let res = f.measure(&mut c, t + Duration::from_secs(1), w);
        assert_eq!(res.memory, ResourcePair::default());
        assert_eq!(res.disk, ResourcePair::default());
        assert_eq!(res.network, ResourcePair::default());
        assert!(
            linux::net_devices(
                Path::new("/nonexistent-fixture-root"),
                "bad header\nnot counters"
            )
            .is_none()
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::linux::*;
    use super::*;
    use std::time::{Duration, Instant, SystemTime};

    fn ticks(user: u64, idle: u64) -> HostCpu {
        parse_cpu_line(&format!("cpu {user} 0 0 {idle} 0 0 0 0 33 7")).unwrap()
    }

    fn raw(user: u64, idle: u64, own: u64) -> Raw {
        Raw {
            cpu: Some(ticks(user, idle)),
            online: Some("0-3".into()),
            process_cpu: Some(own),
            rss: Some(8 * 1024),
            used_mem: Some(64 * 1024),
            process_disk: Some(Duplex(40, 80)),
            disk: Some(vec![Device(3, 9, 7, Duplex(9, 20))]),
            net: Some(vec![Device(8, 8, 0, Duplex(30, 10))]),
        }
    }

    #[test]
    fn sampling_skew_cannot_report_a_process_busier_than_the_inclusive_host() {
        let mut c = ResourcesCollector::default();
        let t = Instant::now();
        let w = SystemTime::UNIX_EPOCH;
        c.advance(raw(100, 100, 3), t, w);
        let out = c.advance(
            raw(101, 109, 5),
            t + Duration::from_secs(1),
            w + Duration::from_secs(1),
        );
        assert_eq!(
            out.cpu,
            ResourcePair {
                bluebox: None,
                system: Some(10.)
            }
        );
    }
    #[test]
    fn samples_have_real_units_and_first_rates_are_unknown() {
        let mut c = ResourcesCollector::default();
        let t = Instant::now();
        let w = SystemTime::UNIX_EPOCH;
        let a = c.advance(raw(100, 200, 20), t, w);
        assert_eq!(a.captured_at, w);
        assert_eq!(a.cpu, ResourcePair::default());
        assert_eq!(
            a.memory,
            ResourcePair {
                bluebox: Some(8192.),
                system: Some(65536.)
            }
        );
        assert_eq!(a.disk.system, None);
        let mut next = raw(120, 260, 24);
        next.process_disk = Some(Duplex(48, 92));
        next.disk.as_mut().unwrap()[0].3 = Duplex(12, 21);
        next.net.as_mut().unwrap()[0].3 = Duplex(46, 18);
        let b = c.advance(next, t + Duration::from_secs(2), w);
        assert_eq!(
            b.cpu,
            ResourcePair {
                bluebox: Some(5.),
                system: Some(25.)
            }
        );
        assert_eq!(
            b.disk,
            ResourcePair {
                bluebox: Some(10.),
                system: Some(1024.)
            }
        );
        assert_eq!(
            b.network,
            ResourcePair {
                bluebox: None,
                system: Some(12.)
            }
        );
        c.reset();
        assert_eq!(
            c.advance(raw(130, 300, 24), t + Duration::from_secs(3), w)
                .disk,
            ResourcePair::default()
        );
    }

    #[test]
    fn known_zero_is_not_invented_for_missing_data() {
        let mut c = ResourcesCollector::default();
        let t = Instant::now();
        let w = SystemTime::UNIX_EPOCH;
        c.advance(raw(100, 100, 1), t, w);
        let mut now = raw(100, 120, 1);
        now.net = None;
        now.rss = None;
        let b = c.advance(now, t + Duration::from_secs(1), w);
        assert_eq!(
            b.cpu,
            ResourcePair {
                bluebox: Some(0.),
                system: Some(0.)
            }
        );
        assert_eq!(
            b.disk,
            ResourcePair {
                bluebox: Some(0.),
                system: Some(0.)
            }
        );
        assert_eq!(b.network, ResourcePair::default());
        assert_eq!(b.memory.bluebox, None);
        let c = c.advance(raw(100, 130, 1), t + Duration::from_secs(2), w);
        assert_eq!(c.network.system, None, "one good sample is not a rate");
    }

    #[test]
    fn stable_source_sets_monotonic_directions_and_interval_are_required() {
        let t = Instant::now();
        let w = SystemTime::UNIX_EPOCH;
        for kind in 0..5 {
            let mut c = ResourcesCollector::default();
            c.advance(raw(100, 100, 1), t, w);
            let mut next = raw(120, 130, 2);
            match kind {
                0 => next.net.as_mut().unwrap()[0].3 = Duplex(29, 100_000),
                1 => next.net.as_mut().unwrap()[0].0 = 44,
                2 => next
                    .net
                    .as_mut()
                    .unwrap()
                    .push(Device(9, 9, 0, Duplex(50, 90))),
                3 => next.net = Some(vec![]),
                _ => {}
            }
            let now = if kind == 4 {
                t
            } else {
                t + Duration::from_secs(1)
            };
            assert_eq!(c.advance(next, now, w).network.system, None);
        }
        let mut c = ResourcesCollector::default();
        c.advance(raw(100, 100, 1), t, w);
        let mut next = raw(120, 130, 2);
        next.online = Some("0-7".into());
        next.disk.as_mut().unwrap()[0].2 = 19;
        let out = c.advance(next, t + Duration::from_secs(1), w);
        assert_eq!(out.cpu, ResourcePair::default());
        assert_eq!(out.disk.system, None);
        assert_eq!(out.disk.bluebox, Some(0.));
    }

    #[test]
    fn parsing_distinguishes_system_cpu_self_only_memory_and_storage_io() {
        assert_eq!(
            parse_cpu_line("cpu 10 1 3 60 2 5 7 0 100 30"),
            Some(HostCpu([10, 1, 3, 60, 2, 5, 7, 0]))
        );
        assert_eq!(parse_cpu_line("cpu0 10 1 3 60"), None);
        assert_eq!(parse_cpu_line("cpu 1 invalid 2 3"), None);
        assert_eq!(
            parse_process_stat("123 (command ) with spaces)) S 1 2 3 4 5 6 7 8 9 10 45 5 333 333"),
            Some(50)
        );
        assert_eq!(parse_process_stat("1 (broken) S 1"), None);
        assert_eq!(
            memory_used("MemTotal: 120 kB\nMemAvailable: 60 kB\nMemFree: 20 kB"),
            Some(60 * 1024)
        );
        assert_eq!(memory_used("MemTotal: 120 kB\nMemFree: 20 kB"), None);
        assert_eq!(memory_used("MemTotal: 1 kB\nMemAvailable: 2 kB"), None);
        assert_eq!(memory_kb("VmRSS: 9 MB", "VmRSS"), None);
        assert_eq!(memory_kb("VmRSS: 18446744073709551615 kB", "VmRSS"), None);
        assert_eq!(
            process_io(
                "rchar: 999\nwchar: 999\nread_bytes: 12\nwrite_bytes: 21\ncancelled_write_bytes: 9"
            ),
            Some(Duplex(12, 21))
        );
        assert_eq!(process_io("rchar: 999\nwchar: 999"), None);
    }
}

#[cfg(all(test, not(target_os = "linux")))]
#[test]
fn unqualified_platform_never_reports_measurements() {
    let mut collector = ResourcesCollector::default();
    for _ in 0..2 {
        let result = collector.sample();
        assert_eq!(result, ResourceSample::unavailable(result.captured_at));
    }
}
