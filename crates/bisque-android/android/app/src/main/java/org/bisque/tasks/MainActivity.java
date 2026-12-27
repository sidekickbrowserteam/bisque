package org.bisque.tasks;

import com.google.androidgamesdk.GameActivity;

/** The app is in Rust: `android_main` in `src/lib.rs`. */
public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("bisque_android");
    }
}
