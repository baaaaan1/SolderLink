import { Channel, invoke } from '@tauri-apps/api/core';

export type FirmwarePhase = 'checking' | 'switching' | 'waitingForHid' | 'writing' | 'verifying' | 'reconnecting';

export type FirmwareProgress = {
  phase: FirmwarePhase;
  written: number;
  total: number;
  uid: string | null;
};

export type FirmwareResult = {
  uid: string;
  version: number;
  portName: string;
};

export type FirmwareTarget = { portName: string; recoveryUid: null } | { portName: null; recoveryUid: string };

export function isFirmwarePackage(file: File): boolean {
  const packageHeaderBytes = 28;
  const appSlotBytes = 0x0801fc00 - 0x08002000;
  return /\.t210$/i.test(file.name) && file.size >= packageHeaderBytes + 8 && file.size <= packageHeaderBytes + appSlotBytes;
}

export function isFirmwareUid(uid: string): boolean {
  return /^[\dA-F]{12}$/i.test(uid.trim());
}

export async function updateStationFirmware(
  file: File,
  target: FirmwareTarget,
  onUpdate: (progress: FirmwareProgress) => void,
): Promise<FirmwareResult> {
  const firmware = Array.from(new Uint8Array(await file.arrayBuffer()));
  const onProgress = new Channel<FirmwareProgress>(onUpdate);
  return invoke<FirmwareResult>('update_station_firmware', { ...target, firmware, onProgress });
}
