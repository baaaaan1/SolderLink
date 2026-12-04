export type UpdatePhase =
  | 'idle' | 'unavailable' | 'checking' | 'current' | 'check-error'
  | 'available' | 'downloading' | 'download-error' | 'ready' | 'installing' | 'install-error';

interface DialogMessages {
  about: {
    version: string;
    close: string;
    closeAbout: string;
    description: string;
    liveDescription: string;
    mockDescription: string;
    checkForUpdates: string;
    repositoryError: string;
  };
  update: {
    title: string;
    installedVersion: string;
    availableVersion: string;
    downloadProgress: string;
    technicalDetails: string;
    releaseNotes: string;
    close: string;
    later: string;
    retryCheck: string;
    download: string;
    retryDownload: string;
    installAndRestart: string;
    retryInstall: string;
    status: Record<UpdatePhase, { title: string; description?: string }>;
  };
}

export const dialogMessages: Record<'en' | 'id', DialogMessages> = {
  en: {
    about: {
      version: 'Version',
      close: 'Close',
      closeAbout: 'Close About',
      description: 'Windows desktop monitor for the ABToolkit T210 High-End soldering station.',
      liveDescription: 'Station telemetry and diagnostics',
      mockDescription: 'Simulated telemetry without hardware',
      checkForUpdates: 'Check for Updates',
      repositoryError: 'Could not open GitHub. Copy the link to open it in your browser.',
    },
    update: {
      title: 'T210 Link Updates',
      installedVersion: 'Installed version',
      availableVersion: 'Available version',
      downloadProgress: 'Update download progress',
      technicalDetails: 'Technical details',
      releaseNotes: 'Release Notes',
      close: 'Close',
      later: 'Later',
      retryCheck: 'Retry Check',
      download: 'Download',
      retryDownload: 'Retry Download',
      installAndRestart: 'Install and Restart',
      retryInstall: 'Retry Install',
      status: {
        idle: { title: '' },
        unavailable: {
          title: 'Updates unavailable in this build',
          description: 'Install a signed Windows release of T210 Link to receive updates here.',
        },
        checking: { title: 'Checking for updates…' },
        current: { title: 'T210 Link is up to date' },
        'check-error': { title: 'Could not check for updates' },
        available: { title: 'An update is available' },
        downloading: { title: 'Downloading update…' },
        'download-error': { title: 'Could not download the update' },
        ready: {
          title: 'Ready to install',
          description: 'T210 Link will close and live capture will stop while the update installs.',
        },
        installing: { title: 'Starting the installer…' },
        'install-error': { title: 'Could not start the installer' },
      },
    },
  },
  id: {
    about: {
      version: 'Versi',
      close: 'Tutup',
      closeAbout: 'Tutup dialog Tentang',
      description: 'Aplikasi desktop Windows untuk memantau soldering station ABToolkit T210 High-End.',
      liveDescription: 'Telemetry dan Diagnostics stasiun',
      mockDescription: 'Simulasi telemetry tanpa perangkat',
      checkForUpdates: 'Periksa Update',
      repositoryError: 'Gagal membuka GitHub. Salin tautannya untuk dibuka di browser.',
    },
    update: {
      title: 'Update T210 Link',
      installedVersion: 'Versi terpasang',
      availableVersion: 'Versi tersedia',
      downloadProgress: 'Progres download update',
      technicalDetails: 'Detail teknis',
      releaseNotes: 'Release Notes',
      close: 'Tutup',
      later: 'Nanti',
      retryCheck: 'Periksa Lagi',
      download: 'Download',
      retryDownload: 'Ulangi Download',
      installAndRestart: 'Install dan Restart',
      retryInstall: 'Ulangi Install',
      status: {
        idle: { title: '' },
        unavailable: {
          title: 'Update tidak tersedia pada build ini',
          description: 'Gunakan signed release T210 Link untuk Windows agar fitur update tersedia.',
        },
        checking: { title: 'Memeriksa update…' },
        current: { title: 'T210 Link sudah menggunakan versi terbaru' },
        'check-error': { title: 'Gagal memeriksa update' },
        available: { title: 'Update tersedia' },
        downloading: { title: 'Sedang download update…' },
        'download-error': { title: 'Gagal download update' },
        ready: {
          title: 'Update siap di-install',
          description: 'T210 Link akan ditutup dan perekaman data akan berhenti saat update di-install.',
        },
        installing: { title: 'Menjalankan installer…' },
        'install-error': { title: 'Gagal menjalankan installer' },
      },
    },
  },
};
