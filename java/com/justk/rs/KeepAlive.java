// Thuộc: Android (v1.2.16). Làm: dịch vụ nền (foreground service) giữ app sống và giữ mạng khi tắt màn hình / ẩn app, trong lúc đang phát nhạc hoặc đang lưu nhạc về máy; hiện một thông báo cố định (Android bắt buộc). Rust (src/platform/wake.rs) gọi start / stop. Không làm: phát nhạc, tải nhạc, thông báo nhạc (notify.rs).
package com.justk.rs;

import android.app.Activity;
import android.app.Application;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.os.Build;
import android.os.Bundle;
import android.os.IBinder;

public class KeepAlive extends Service {
    private static boolean watching;
    // v1.2.19: winit không thoát vòng lặp khi Activity bị hủy -> luồng giao diện kẹt (màn trắng). Tắt hẳn tiến trình TRƯỚC khi hủy để lần mở sau chạy mới.
    public static synchronized void watch(final Activity act) {
        if (watching || Build.VERSION.SDK_INT < 29) return;
        watching = true;
        act.getApplication().registerActivityLifecycleCallbacks(new Application.ActivityLifecycleCallbacks() {
            @Override public void onActivityPreDestroyed(Activity a) {
                if (!(a instanceof android.app.NativeActivity)) return;
                try { NotificationManager nm = (NotificationManager) a.getSystemService(Context.NOTIFICATION_SERVICE); nm.cancelAll(); } catch (Throwable t) { }
                stop(a);
                android.os.Process.killProcess(android.os.Process.myPid());
            }
            @Override public void onActivityCreated(Activity a, Bundle b) { }
            @Override public void onActivityStarted(Activity a) { }
            @Override public void onActivityResumed(Activity a) { }
            @Override public void onActivityPaused(Activity a) { }
            @Override public void onActivityStopped(Activity a) { }
            @Override public void onActivitySaveInstanceState(Activity a, Bundle b) { }
            @Override public void onActivityDestroyed(Activity a) { }
        });
    }
    public static void start(Context c) {
        try { Intent i = new Intent(c, KeepAlive.class); if (Build.VERSION.SDK_INT >= 26) c.startForegroundService(i); else c.startService(i); } catch (Throwable t) { }
    }
    public static void stop(Context c) {
        try { c.stopService(new Intent(c, KeepAlive.class)); } catch (Throwable t) { }
    }
    @Override public int onStartCommand(Intent intent, int flags, int id) {
        try {
            NotificationManager nm = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
            nm.createNotificationChannel(new NotificationChannel("justk_bg", "Chạy nền", NotificationManager.IMPORTANCE_MIN));
            Notification n = new Notification.Builder(this, "justk_bg").setSmallIcon(android.R.drawable.ic_media_play)
                .setContentTitle("JUST.K đang chạy nền").setContentText("Giữ nhạc và lưu nhạc khi tắt màn hình").setOngoing(true).build();
            if (Build.VERSION.SDK_INT >= 29) startForeground(7100, n, 2 | 1); // 2 = mediaPlayback, 1 = dataSync
            else startForeground(7100, n);
        } catch (Throwable t) { stopSelf(); }
        return START_NOT_STICKY;
    }
    @Override public IBinder onBind(Intent i) { return null; }
}
