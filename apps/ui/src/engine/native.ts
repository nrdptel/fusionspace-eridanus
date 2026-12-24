// The engine as native code, behind the desktop shell's commands (`apps/desktop/src/commands.rs`).
import { Channel, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Drag, Engine } from './engine';

export const native: Engine = {
  desktop: true,
  start: () => invoke('start'),
  open: (source) => invoke('open', { source }),
  drawing: (document, configuration) => invoke('drawing', { document, configuration }),
  fly: (document, configuration, launch) => invoke('fly', { document, configuration, launch }),
  ranges(document, configuration, launch, progress) {
    const channel = new Channel<number>();
    channel.onmessage = progress;
    return invoke('ranges', { document, configuration, launch, progress: channel });
  },
  stopRanges: () => void invoke('stop_ranges'),
  savePreferences: (preferences) => void invoke('save_preferences', { preferences }),
  onMenu: (act) => void listen<string>('menu', (event) => act(event.payload)),
  onDrag: (act) => void listen<Drag>('drag', (event) => act(event.payload)),
};
