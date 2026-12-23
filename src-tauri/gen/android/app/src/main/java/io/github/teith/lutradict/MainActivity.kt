package io.github.teith.lutradict

import android.content.Intent
import android.os.Bundle
import android.view.KeyEvent
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import dict.host.prepare
import dict.host.takeBack
import dict.host.turnPage

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  override fun onWebViewCreate(webView: WebView) = prepare(this, webView)

  override fun dispatchKeyEvent(event: KeyEvent) = turnPage(this, event) || super.dispatchKeyEvent(event)

  override fun onWebViewHistoryChanged(webView: WebView) {
    super.onWebViewHistoryChanged(webView)
    takeBack(this, webView)
  }

  override fun onNewIntent(intent: Intent) {
    setIntent(intent)
    super.onNewIntent(intent)
  }
}
