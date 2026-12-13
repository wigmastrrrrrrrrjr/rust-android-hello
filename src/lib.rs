//! A minimal Android app that says hello, written entirely in Rust.
//!
//! The UI is described with Slint and rendered by Slint's Android backend,
//! which runs inside an `android.app.NativeActivity`. There is no Java or
//! Kotlin UI code in this project.

slint::slint! {
    #[edition = "1.19"]
    export component HelloWindow inherits Window {
        title: "Rust Hello";
        width: 360px;
        height: 640px;
        background: #0f1020;

        VerticalLayout {
            alignment: center;
            spacing: 14px;

            Text {
                text: "Hello, World!";
                color: #ffb86c;
                font-size: 42px;
                horizontal-alignment: center;
            }

            Text {
                text: "Made with Rust + Slint";
                color: #8be9fd;
                font-size: 18px;
                horizontal-alignment: center;
            }
        }
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("failed to initialize the Slint Android backend");

    let window = HelloWindow::new().expect("failed to create the main window");
    window.run().expect("failed to run the main window");
}
