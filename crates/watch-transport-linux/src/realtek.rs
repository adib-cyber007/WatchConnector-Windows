//! Restore the installed RTL8821C RAM patch after WinUSB power transitions.
//! Uses the existing OEM firmware, never writes flash or changes the BD_ADDR.
use super::{Decoder, Endpoints, usb_error};
use rusb::{Context, DeviceHandle};
use std::{
    io,
    time::{Duration, Instant},
};

fn command(
    handle: &DeviceHandle<Context>,
    pipes: Endpoints,
    opcode: u16,
    parameters: &[u8],
) -> io::Result<Vec<u8>> {
    let mut bytes = opcode.to_le_bytes().to_vec();
    bytes.push(parameters.len() as u8);
    bytes.extend_from_slice(parameters);
    if handle
        .write_control(0x20, 0, 0, 0, &bytes, Duration::from_secs(2))
        .map_err(usb_error)?
        != bytes.len()
    {
        return Err(io::Error::other("Short Realtek initialization command"));
    }
    let mut decoder = Decoder {
        kind: 4,
        bytes: vec![],
    };
    let mut buffer = vec![0; pipes.event_packet_size as usize];
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        match handle.read_interrupt(pipes.events, &mut buffer, Duration::from_millis(500)) {
            Ok(count) => {
                for packet in decoder.accept(&buffer[..count])? {
                    if packet.len() >= 7
                        && packet[1] == 0x0e
                        && u16::from_le_bytes([packet[4], packet[5]]) == opcode
                    {
                        if packet[6] != 0 {
                            return Err(io::Error::other(format!(
                                "Realtek command 0x{opcode:04x} rejected: status 0x{:02x}",
                                packet[6]
                            )));
                        }
                        return Ok(packet[6..].to_vec());
                    }
                }
            }
            Err(rusb::Error::Timeout) => {}
            Err(error) => return Err(usb_error(error)),
        }
    }
    Err(io::Error::other(format!(
        "Realtek command 0x{opcode:04x} timed out"
    )))
}

fn check_trailer_project(firmware: &[u8], expected_project: u8) -> io::Result<()> {
    let invalid = || io::Error::other("Invalid installed Realtek firmware");
    if firmware.len() < 22 || firmware[firmware.len() - 4..] != [0x51, 0x04, 0xfd, 0x77] {
        return Err(invalid());
    }
    let mut cursor = firmware.len() - 4;
    let mut project = None;
    while cursor >= 3 {
        let opcode = firmware[cursor - 1];
        if opcode == 0xff {
            break;
        }
        let length = firmware[cursor - 2] as usize;
        if length == 0 || length + 2 > cursor {
            return Err(invalid());
        }
        if opcode == 0 && length == 1 {
            project = Some(firmware[cursor - 3]);
            break;
        }
        cursor -= length + 2;
    }
    if project != Some(expected_project) {
        return Err(invalid());
    }
    Ok(())
}

fn patch(firmware: &[u8], rom: u8, expected_project: u8) -> io::Result<Vec<u8>> {
    let invalid = || io::Error::other("Invalid installed Realtek firmware");
    if firmware.len() < 22 || &firmware[..8] != b"Realtech" {
        return Err(invalid());
    }
    check_trailer_project(firmware, expected_project)?;
    let count = u16::from_le_bytes([firmware[12], firmware[13]]) as usize;
    let table_end = 14 + 8 * count;
    if count == 0 || table_end > firmware.len() - 4 {
        return Err(invalid());
    }
    let mut result = None;
    for index in 0..count {
        let chip = 14 + 2 * index;
        if u16::from_le_bytes([firmware[chip], firmware[chip + 1]]) != rom as u16 + 1 {
            continue;
        }
        if result.is_some() {
            return Err(invalid());
        }
        let length_at = 14 + 2 * count + 2 * index;
        let length = u16::from_le_bytes([firmware[length_at], firmware[length_at + 1]]) as usize;
        let offset_at = 14 + 4 * count + 4 * index;
        let offset =
            u32::from_le_bytes(firmware[offset_at..offset_at + 4].try_into().unwrap()) as usize;
        if length < 4
            || offset < table_end
            || offset
                .checked_add(length)
                .is_none_or(|end| end > firmware.len() - 4)
        {
            return Err(invalid());
        }
        let mut bytes = firmware[offset..offset + length].to_vec();
        bytes[length - 4..].copy_from_slice(&firmware[8..12]);
        result = Some(bytes);
    }
    result.ok_or_else(invalid)
}

fn patch_v2(firmware: &[u8], rom: u8, key_id: u8, expected_project: u8) -> io::Result<Vec<u8>> {
    let invalid = || io::Error::other("Invalid installed Realtek V2 firmware");
    if firmware.len() < 27 || &firmware[..8] != b"RTBTCore" {
        return Err(invalid());
    }
    check_trailer_project(firmware, expected_project)?;
    let num_sections = u32::from_le_bytes(firmware[16..20].try_into().unwrap()) as usize;
    let body_end = firmware.len() - 7;
    let mut cursor = 20usize;
    let mut subsecs: Vec<(u8, usize, &[u8])> = Vec::new();
    let mut order = 0usize;
    for _ in 0..num_sections {
        if cursor + 8 > body_end {
            break;
        }
        let opcode = u32::from_le_bytes(firmware[cursor..cursor + 4].try_into().unwrap());
        let sec_len = u32::from_le_bytes(firmware[cursor + 4..cursor + 8].try_into().unwrap()) as usize;
        cursor += 8;
        let Some(sec_end) = cursor.checked_add(sec_len) else {
            return Err(invalid());
        };
        if sec_end > body_end {
            return Err(invalid());
        }
        let sec = &firmware[cursor..sec_end];
        cursor = sec_end;
        if !matches!(opcode, 1 | 2 | 3) || (opcode == 3 && key_id == 0) {
            continue;
        }
        if sec.len() < 4 {
            return Err(invalid());
        }
        let num_subsecs = u16::from_le_bytes([sec[0], sec[1]]) as usize;
        let mut pos = 4usize;
        for _ in 0..num_subsecs {
            if pos + 8 > sec.len() {
                break;
            }
            let eco = sec[pos];
            let prio = sec[pos + 1];
            let sec_key_id = sec[pos + 2];
            let sub_len = u32::from_le_bytes(sec[pos + 4..pos + 8].try_into().unwrap()) as usize;
            pos += 8;
            let Some(sub_end) = pos.checked_add(sub_len) else {
                return Err(invalid());
            };
            if sub_end > sec.len() {
                break;
            }
            let data = &sec[pos..sub_end];
            pos = sub_end;
            if eco != rom.saturating_add(1) {
                continue;
            }
            if opcode == 3 && sec_key_id != key_id {
                continue;
            }
            subsecs.push((prio, order, data));
            order += 1;
        }
    }
    if subsecs.is_empty() {
        return Err(invalid());
    }
    subsecs.sort_by_key(|&(prio, idx, _)| (prio, idx));
    let mut out = Vec::new();
    for (_, _, data) in subsecs {
        out.extend_from_slice(data);
    }
    Ok(out)
}

pub(super) fn initialize(
    handle: &DeviceHandle<Context>,
    pipes: Endpoints,
    vendor_id: u16,
    product_id: u16,
) -> io::Result<()> {
    command(handle, pipes, 0x0c03, &[])?;
    let version = command(handle, pipes, 0x1001, &[])?;
    if version.len() != 9 {
        return Err(io::Error::other("Invalid Realtek version response"));
    }
    let (expected_project, firmware_name, bundled_name, is_unpatched_rom) =
        match (vendor_id, product_id) {
            // RTL8821C unpatched ROM: HCI/LMP 4.2, revision 12, manufacturer 0x005d, lmp_subver 0x8821.
            (0x0bda, 0xb00e) => (
                10u8,
                "rtl8821c_mp_chip_bt40_fw_asic_rom_patch_new",
                None,
                version == [0, 8, 12, 0, 8, 0x5d, 0, 0x21, 0x88],
            ),
            // RTL8852B unpatched ROM: manufacturer 0x005d, lmp_subver 0x8852.
            (0x0bda, 0x4853) | (0x13d3, 0x3571) => (
                20u8,
                "rtl8852b_mp_chip_bt40_fw_asic_rom_patch_new",
                Some("rtl8852bu_fw.bin"),
                version[5..9] == [0x5d, 0, 0x52, 0x88],
            ),
            _ => return Ok(()),
        };
    // Loaded firmware has another revision/subversion and is left in place.
    if !is_unpatched_rom {
        return Ok(());
    }
    let rom = command(handle, pipes, 0xfc6d, &[])?;
    if rom.len() != 2 {
        return Err(io::Error::other("Invalid Realtek ROM response"));
    }
    let mut file = None;
    if let Some(name) = bundled_name
        && let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let candidate = dir.join("firmware").join(name);
        if candidate.is_file() {
            file = Some(candidate);
        }
    }
    let file = match file {
        Some(path) => path,
        None => {
            let mut directory = [0u16; 32768];
            let count = unsafe {
                windows::Win32::System::SystemInformation::GetWindowsDirectoryW(Some(&mut directory))
            } as usize;
            if count == 0 || count >= directory.len() {
                return Err(io::Error::other(
                    "Cannot resolve installed Realtek firmware",
                ));
            }
            std::path::PathBuf::from(String::from_utf16_lossy(&directory[..count]))
                .join(firmware_name)
        }
    };
    if std::fs::metadata(&file)?.len() > 1024 * 1024 {
        return Err(io::Error::other("Installed Realtek firmware is oversized"));
    }
    let firmware = std::fs::read(&file)?;
    let is_v2 = firmware.starts_with(b"RTBTCore");
    let bytes = if is_v2 {
        let key_id = match command(handle, pipes, 0xfc61, &[0x10, 0xa4, 0xad, 0x00, 0xb0]) {
            Ok(reply) if reply.len() >= 2 => reply[1],
            _ => 0,
        };
        patch_v2(&firmware, rom[1], key_id, expected_project)?
    } else {
        patch(&firmware, rom[1], expected_project)?
    };
    // The final fragment is required even for an exact multiple of 252 bytes.
    let fragments = bytes.len() / 252 + 1;
    let mut sequence = 0u8;
    for index in 0..fragments {
        let last = index + 1 == fragments;
        let start = index * 252;
        let mut parameters = vec![sequence | if last { 0x80 } else { 0 }];
        parameters.extend_from_slice(&bytes[start..std::cmp::min(start + 252, bytes.len())]);
        let reply = command(handle, pipes, 0xfc20, &parameters)?;
        if reply.len() != 2 || reply[1] != parameters[0] {
            return Err(io::Error::other(
                "Realtek firmware fragment was not acknowledged",
            ));
        }
        sequence = if sequence == 0x7f { 1 } else { sequence + 1 };
    }
    let updated = command(handle, pipes, 0x1001, &[])?;
    if is_v2 {
        if updated.len() != 9 || updated[5..9] == [0x5d, 0, 0x52, 0x88] {
            return Err(io::Error::other(
                "Realtek V2 firmware version readback failed",
            ));
        }
    } else if updated.len() != 9
        || updated[2..4] != firmware[10..12]
        || updated[7..9] != firmware[8..10]
    {
        return Err(io::Error::other("Realtek firmware version readback failed"));
    }
    eprintln!("Realtek {vendor_id:04x}:{product_id:04x} firmware restored and verified");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Vec<u8> {
        let mut data = b"Realtech\x01\x02\x03\x04\x01\x00\x02\x00\x08\x00\x16\x00\x00\x00".to_vec();
        data.extend_from_slice(&[1, 2, 3, 4, 0, 0, 0, 0, 0xff, 10, 1, 0, 0x51, 4, 0xfd, 0x77]);
        data
    }
    fn fixture_v2() -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(b"RTBTCore");
        data.extend_from_slice(&[0xff, 0x28, 0x35, 0x01, 0x4a, 0x5b, 0x02, 0x00]);
        data.extend_from_slice(&1u32.to_le_bytes()); // num_sections = 1
        data.extend_from_slice(&1u32.to_le_bytes()); // opcode = 1 (SNIPPETS)
        data.extend_from_slice(&16u32.to_le_bytes()); // section len = 4 + 8 + 4
        data.extend_from_slice(&1u16.to_le_bytes()); // num_subsecs = 1
        data.extend_from_slice(&0u16.to_le_bytes()); // reserved
        data.extend_from_slice(&[2, 15, 0, 0]); // eco=2 (rom=1), prio=15
        data.extend_from_slice(&4u32.to_le_bytes()); // sub_len = 4
        data.extend_from_slice(&[0xaa, 0xbb, 0xcc, 0xdd]);
        data.extend_from_slice(&[0xff, 20, 1, 0, 0x51, 0x04, 0xfd, 0x77]);
        data
    }
    #[test]
    fn cut_selection_and_firmware_version_are_validated() {
        assert_eq!(patch(&fixture(), 1, 10).unwrap(), [1, 2, 3, 4, 1, 2, 3, 4]);
        assert!(patch(&fixture(), 0, 10).is_err());
        for end in 0..fixture().len() {
            assert!(patch(&fixture()[..end], 1, 10).is_err());
        }
        let mut wrong = fixture();
        wrong[31] = 13;
        assert!(patch(&wrong, 1, 10).is_err());
        let mut wrong = fixture();
        wrong[18] = 0xff;
        assert!(patch(&wrong, 1, 10).is_err());
    }
    #[test]
    fn v2_section_and_project_are_validated() {
        assert_eq!(
            patch_v2(&fixture_v2(), 1, 0, 20).unwrap(),
            [0xaa, 0xbb, 0xcc, 0xdd]
        );
        assert!(patch_v2(&fixture_v2(), 0, 0, 20).is_err());
        assert!(patch_v2(&fixture_v2(), 1, 0, 10).is_err());
    }
}
