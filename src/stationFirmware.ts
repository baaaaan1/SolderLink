import { Channel, invoke } from '@tauri-apps/api/core';
import type { FirmwareIdentity, UsbIdentity } from './telemetry';

export type FirmwarePhase =
  | 'checking' | 'switching' | 'waitingForHid' | 'sendingManifest' | 'writing' | 'verifying' | 'reconnecting';

export type FirmwareProgress = {
  phase: FirmwarePhase;
  written: number;
  total: number;
  uid: string | null;
};

export type FirmwareResult = FirmwareIdentity & {
  uid: string;
  version: number;
  portName: string;
  identity: UsbIdentity;
};

export type FirmwareTarget = { portName: string; recoveryUid: null } | { portName: null; recoveryUid: string };

export type FirmwareUpdateOutcome =
  | { status: 'installed'; station: FirmwareResult }
  | { status: 'serialBackupRequired'; uid: string };

const firmwareErrorCodes = [
  'keyMissing', 'packageLegacy', 'packageFormat', 'packageLength',
  'packageTarget', 'packageVersion', 'packageSignature', 'packageDigest', 'packageLayout',
  'migrationRequired', 'protocolUnsupported', 'rollback', 'journalUnavailable', 'consentCancelled', 'consentExpired', 'device',
] as const;

export type FirmwareErrorCode = (typeof firmwareErrorCodes)[number];
export type FirmwareError = { code: FirmwareErrorCode; detail?: string };
export type FirmwarePackageSelectionError = 'rawBinary' | 'extension';

export function listStationUsbSerials(): Promise<string[]> {
  return invoke<string[]>('list_station_usb_serials');
}

export function getFirmwarePackageSelectionError(file: File): FirmwarePackageSelectionError | undefined {
  const name = file.name.toLowerCase();
  if (name.endsWith('.t210')) return;
  return name.endsWith('.bin') ? 'rawBinary' : 'extension';
}

export async function readFirmwarePackage(file: File): Promise<number[]> {
  const maxPackageBytes = 152 + 0x1A000;
  // Keep one extra byte so Rust can reject oversized packages using the bounded prefix.
  const buffer = await file.slice(0, maxPackageBytes + 1).arrayBuffer();
  return Array.from(new Uint8Array(buffer));
}

export function validateStationFirmware(firmware: number[]): Promise<void> {
  return invoke<void>('validate_station_firmware', { firmware });
}

export function describeFirmwareError(error: unknown): FirmwareError {
  if (typeof error === 'object' && error !== null && 'code' in error) {
    const code = firmwareErrorCodes.find((candidate) => candidate === error.code);
    if (code) {
      const detail = 'detail' in error && typeof error.detail === 'string' ? error.detail : undefined;
      return { code, detail };
    }
  }
  return { code: 'device', detail: error instanceof Error ? error.message : String(error) };
}

export function isFirmwareUid(uid: string): boolean {
  return /^[\dA-F]{12}$/i.test(uid.trim());
}

export function updateStationFirmware(
  firmware: number[],
  target: FirmwareTarget,
  onUpdate: (progress: FirmwareProgress) => void,
  backedUpUid?: string,
): Promise<FirmwareUpdateOutcome> {
  const onProgress = new Channel<FirmwareProgress>(onUpdate);
  return invoke<FirmwareUpdateOutcome>('update_station_firmware', { ...target, firmware, onProgress, backedUpUid });
}
