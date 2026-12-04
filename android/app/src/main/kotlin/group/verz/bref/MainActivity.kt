package group.verz.bref

import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.material3.Text

/**
 * The only activity. It owns the Compose tree and the process lifetime, and
 * nothing else: identity, sessions, storage and transport all live in the Rust
 * core behind UniFFI (see ../core and ../ffi).
 *
 * Screen sequence is DESIGN.md §4: conversation list, thread, composer,
 * pairing, node status, settings. This stub stands in for the first of them.
 */
class MainActivity : ComponentActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        // Security, not polish: without this the recents thumbnail keeps a
        // screenshot of decrypted messages in the system task manager.
        window.setFlags(
            WindowManager.LayoutParams.FLAG_SECURE,
            WindowManager.LayoutParams.FLAG_SECURE,
        )

        // TODO: BrevCore.open(filesDir, sealedSeedFromKeystore()) before setContent.
        setContent {
            Text("Bréf")
        }
    }
}
