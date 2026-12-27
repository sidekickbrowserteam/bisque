package org.bisque.tasks;

import com.google.androidgamesdk.GameActivity;

/** The app is in Rust: `android_main` in `src/lib.rs`. */
public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("bisque_android_lab");
    }

    /**
     * A second window in this process would stay empty: winit can only have one. When Android wants one at once, because a
     * setting changed, the app is started from the beginning; else Android does it when the app is used again.
     */
    @Override
    protected void onDestroy() {
        if (isChangingConfigurations()) {
            getApplicationContext().startActivity(android.content.Intent.makeRestartActivityTask(getComponentName()));
        }
        android.os.Process.killProcess(android.os.Process.myPid());
    }
}
