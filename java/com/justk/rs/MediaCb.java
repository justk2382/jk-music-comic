// Thuộc: Android (v1.2.10). Làm: nhận nút trên màn hình khóa (MediaSession) và ghi lệnh vào trường tĩnh; Rust (src/platform/notify.rs) đọc 4 lần / giây. Không làm: phát nhạc.
package com.justk.rs;

import android.media.session.MediaSession;

public class MediaCb extends MediaSession.Callback {
    public static volatile int act;   // 1 Phát, 2 Dừng, 3 Kế, 4 Trước, 5 Tua
    public static volatile long pos;  // ms, cho Tua
    @Override public void onPlay() { act = 1; }
    @Override public void onPause() { act = 2; }
    @Override public void onSkipToNext() { act = 3; }
    @Override public void onSkipToPrevious() { act = 4; }
    @Override public void onSeekTo(long p) { pos = p; act = 5; }
}
