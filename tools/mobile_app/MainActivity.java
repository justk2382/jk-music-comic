// Thuộc: MOBILE (app Android). Làm: bắt nút Back phần cứng ở phần Android gốc: ở Khám phá thì thoát app, nơi khác thì chạy history.back() trong giao diện (lịch sử do web/mobile/m_app.js dựng). Không làm: dựng lịch sử, logic giao diện. Quy trình dựng APK (android.yml) chép file này đè MainActivity.java do Capacitor sinh.
package vn.justk.rs;

import android.os.Bundle;
import androidx.activity.OnBackPressedCallback;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {
    private static final String JS = "(function(){var h=location.hash;if(/^#?\\/?$/.test(h))return 'exit';if(history.length>1){history.back();return 'back';}location.hash='#/';return 'back';})()";

    @Override
    public void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
            @Override
            public void handleOnBackPressed() {
                if (getBridge() == null || getBridge().getWebView() == null) { finish(); return; }
                getBridge().getWebView().evaluateJavascript(JS, value -> {
                    if (!"\"back\"".equals(value)) finish();
                });
            }
        });
    }
}
