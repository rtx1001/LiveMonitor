use libloading::Library;
use serde::Serialize;
use std::{
    ffi::c_void,
    path::PathBuf,
    time::{Duration, Instant},
};

type Handle = *mut c_void;

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        security: *const c_void,
        creation: u32,
        flags: u32,
        template: Handle,
    ) -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
    fn DeviceIoControl(
        handle: Handle,
        code: u32,
        input: *const c_void,
        input_size: u32,
        output: *mut c_void,
        output_size: u32,
        returned: *mut u32,
        overlapped: *mut c_void,
    ) -> i32;
}

struct Device(Handle);
impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

impl Device {
    fn open(index: u32) -> Option<Self> {
        let name: Vec<u16> = format!("\\\\.\\PhysicalDrive{index}\0")
            .encode_utf16()
            .collect();
        let handle = unsafe {
            CreateFileW(
                name.as_ptr(),
                0,
                3,
                std::ptr::null(),
                3,
                0,
                std::ptr::null_mut(),
            )
        };
        (handle as isize != -1).then_some(Self(handle))
    }

    fn ioctl(&self, code: u32, input: &[u8]) -> Option<Vec<u8>> {
        let mut output = vec![0u8; 4096];
        let mut returned = 0;
        let ok = unsafe {
            DeviceIoControl(
                self.0,
                code,
                input.as_ptr().cast(),
                input.len() as u32,
                output.as_mut_ptr().cast(),
                output.len() as u32,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 || returned as usize > output.len() {
            return None;
        }
        output.truncate(returned as usize);
        Some(output)
    }

    fn property(&self, id: u32) -> Option<Vec<u8>> {
        let mut query = [0u8; 12];
        query[..4].copy_from_slice(&id.to_le_bytes());
        self.ioctl(0x002d1400, &query)
    }
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}
fn u64_at(bytes: &[u8], offset: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        bytes.get(offset..offset + 8)?.try_into().ok()?,
    ))
}

fn storage_temperature(bytes: &[u8]) -> Option<f64> {
    if bytes.len() < 40 || u32_at(bytes, 4)? as usize > bytes.len() {
        return None;
    }
    let count = u16::from_le_bytes(bytes[12..14].try_into().ok()?);
    if count == 0 || 24 + usize::from(count) * 16 > bytes.len() {
        return None;
    }
    let value = i16::from_le_bytes(bytes[26..28].try_into().ok()?);
    (value > 0 && value <= 125).then_some(value as f64)
}

fn package_temperature(target_msr: u64, status: u64) -> Option<f64> {
    let target = ((target_msr >> 16) & 0xff) as i32;
    if status & (1 << 31) == 0 || !(50..=125).contains(&target) {
        return None;
    }
    let temperature = target - ((status >> 16) & 0x7f) as i32;
    (temperature > 0 && temperature <= 125).then_some(temperature as f64)
}

#[derive(Clone, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SsdReading {
    pub id: u32,
    pub name: String,
    pub temperature: Option<f64>,
    pub read_bytes_per_sec: Option<f64>,
    pub write_bytes_per_sec: Option<f64>,
}

struct Ssd {
    device: Device,
    reading: SsdReading,
    previous: Option<(u64, u64, Instant)>,
    temperature_time: Option<Instant>,
}

#[derive(Default)]
pub struct StorageMonitor {
    disks: Vec<Ssd>,
    discovery_time: Option<Instant>,
}

impl StorageMonitor {
    pub fn sample(&mut self) -> Vec<SsdReading> {
        if self
            .discovery_time
            .map_or(true, |time| time.elapsed() >= Duration::from_secs(30))
        {
            self.discovery_time = Some(Instant::now());
            self.disks.retain(|disk| disk.device.property(7).is_some());
            for index in 0..64 {
                if self.disks.iter().any(|disk| disk.reading.id == index) {
                    continue;
                }
                let Some(device) = Device::open(index) else {
                    continue;
                };
                // Require a positive non-rotational report; unknown devices and HDDs are excluded.
                let Some(seek) = device.property(7) else {
                    continue;
                };
                if seek.len() < 9 || seek[8] != 0 {
                    continue;
                }
                let Some(descriptor) = device.property(0) else {
                    continue;
                };
                let name = u32_at(&descriptor, 16)
                    .and_then(|offset| descriptor.get(offset as usize..))
                    .map(|value| {
                        String::from_utf8_lossy(
                            value.split(|byte| *byte == 0).next().unwrap_or_default(),
                        )
                        .trim()
                        .to_string()
                    })
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| format!("SSD {index}"));
                self.disks.push(Ssd {
                    device,
                    reading: SsdReading {
                        id: index,
                        name,
                        temperature: None,
                        read_bytes_per_sec: None,
                        write_bytes_per_sec: None,
                    },
                    previous: None,
                    temperature_time: None,
                });
            }
        }
        for disk in &mut self.disks {
            let now = Instant::now();
            let counters = disk
                .device
                .ioctl(0x00070020, &[])
                .and_then(|bytes| Some((u64_at(&bytes, 0)?, u64_at(&bytes, 8)?)));
            disk.reading.read_bytes_per_sec = None;
            disk.reading.write_bytes_per_sec = None;
            if let Some((read, written)) = counters {
                if let Some((old_read, old_written, time)) = disk.previous {
                    let seconds = now.duration_since(time).as_secs_f64();
                    if seconds > 0.0 && read >= old_read && written >= old_written {
                        disk.reading.read_bytes_per_sec = Some((read - old_read) as f64 / seconds);
                        disk.reading.write_bytes_per_sec =
                            Some((written - old_written) as f64 / seconds);
                    }
                }
                disk.previous = Some((read, written, now));
            } else {
                disk.previous = None;
            }
            if disk
                .temperature_time
                .map_or(true, |time| time.elapsed() >= Duration::from_secs(10))
            {
                disk.temperature_time = Some(now);
                disk.reading.temperature = disk
                    .device
                    .property(52)
                    .and_then(|bytes| storage_temperature(&bytes));
            }
        }
        self.disks.iter().map(|disk| disk.reading.clone()).collect()
    }
}

type Execute = unsafe extern "system" fn(
    Handle,
    *const u8,
    *const u64,
    usize,
    *mut u64,
    usize,
    *mut usize,
) -> i32;
type Close = unsafe extern "system" fn(Handle) -> i32;

pub struct CpuMonitor {
    _library: Library,
    handle: Handle,
    execute: Execute,
    close: Close,
}
unsafe impl Send for CpuMonitor {}
impl Drop for CpuMonitor {
    fn drop(&mut self) {
        unsafe {
            (self.close)(self.handle);
        }
    }
}

impl CpuMonitor {
    pub fn open() -> Result<Self, String> {
        #[cfg(target_arch = "x86_64")]
        {
            let vendor = std::arch::x86_64::__cpuid(0);
            if (vendor.ebx, vendor.edx, vendor.ecx) != (0x756e6547, 0x49656e69, 0x6c65746e) {
                return Err("CPU package temperature: Intel backend only".into());
            }
            let features = std::arch::x86_64::__cpuid(6);
            if features.eax & (1 << 6) == 0 {
                return Err("CPU package thermal sensor unsupported".into());
            }
        }
        let root = std::env::var_os("ProgramW6432")
            .or_else(|| std::env::var_os("ProgramFiles"))
            .map(PathBuf::from)
            .ok_or("Program Files unavailable")?;
        let path = root.join("PawnIO/PawnIOLib.dll");
        if !path.exists() {
            return Err("PawnIO not installed".into());
        }
        unsafe {
            let library = Library::new(path).map_err(|error| error.to_string())?;
            let open = *library
                .get::<unsafe extern "system" fn(*mut Handle) -> i32>(b"pawnio_open\0")
                .map_err(|e| e.to_string())?;
            let load = *library
                .get::<unsafe extern "system" fn(Handle, *const u8, usize) -> i32>(b"pawnio_load\0")
                .map_err(|e| e.to_string())?;
            let execute = *library
                .get::<Execute>(b"pawnio_execute\0")
                .map_err(|e| e.to_string())?;
            let close = *library
                .get::<Close>(b"pawnio_close\0")
                .map_err(|e| e.to_string())?;
            let mut handle = std::ptr::null_mut();
            let status = open(&mut handle);
            if status < 0 {
                return Err(format!(
                    "PawnIO open failed: 0x{:08X}; check driver/access permissions",
                    status as u32
                ));
            }
            let blob = include_bytes!("../sensors/IntelMSR.bin");
            let status = load(handle, blob.as_ptr(), blob.len());
            if status < 0 {
                close(handle);
                return Err(format!("PawnIO module failed: 0x{:08X}", status as u32));
            }
            Ok(Self {
                _library: library,
                handle,
                execute,
                close,
            })
        }
    }

    fn read_msr(&self, address: u64) -> Option<u64> {
        let mut value = 0;
        let mut count = 0;
        let status = unsafe {
            (self.execute)(
                self.handle,
                b"ioctl_read_msr\0".as_ptr(),
                &address,
                1,
                &mut value,
                1,
                &mut count,
            )
        };
        (status >= 0 && count == 1).then_some(value)
    }

    pub fn temperature(&self) -> Option<f64> {
        package_temperature(self.read_msr(0x1a2)?, self.read_msr(0x1b1)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_package_readings() {
        assert_eq!(
            package_temperature(100 << 16, (1 << 31) | (43 << 16)),
            Some(57.0)
        );
        assert_eq!(package_temperature(100 << 16, 43 << 16), None);
        assert_eq!(package_temperature(0, 1 << 31), None);
        assert_eq!(
            package_temperature(100 << 16, (1 << 31) | (110 << 16)),
            None
        );
    }
    #[test]
    fn rejects_missing_and_truncated_storage_temperature() {
        let mut bytes = vec![0u8; 40];
        bytes[4..8].copy_from_slice(&40u32.to_le_bytes());
        bytes[12..14].copy_from_slice(&1u16.to_le_bytes());
        bytes[26..28].copy_from_slice(&45i16.to_le_bytes());
        assert_eq!(storage_temperature(&bytes), Some(45.0));
        assert_eq!(storage_temperature(&bytes[..28]), None);
        bytes[26..28].copy_from_slice(&0i16.to_le_bytes());
        assert_eq!(storage_temperature(&bytes), None);
        bytes[26..28].copy_from_slice(&i16::MIN.to_le_bytes());
        assert_eq!(storage_temperature(&bytes), None);
        bytes[12..14].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(storage_temperature(&bytes), None);
    }
    #[test]
    #[ignore = "requires live Windows hardware; run explicitly with --ignored --nocapture"]
    fn native_sensor_probe() {
        let mut storage = StorageMonitor::default();
        let _ = storage.sample();
        std::thread::sleep(Duration::from_millis(1000));
        println!("SSD: {:?}", storage.sample());
        match CpuMonitor::open() {
            Ok(cpu) => println!("CPU package: {:?}", cpu.temperature()),
            Err(error) => println!("CPU unavailable: {error}"),
        }
    }
}
