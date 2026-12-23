package dict.host

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.graphics.Color
import android.graphics.Outline
import android.graphics.drawable.ColorDrawable
import android.view.Gravity
import android.view.KeyEvent
import android.view.MotionEvent
import android.os.Build
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewOutlineProvider
import android.view.WindowInsets
import android.view.WindowManager
import android.webkit.WebView
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import java.util.WeakHashMap
import kotlin.math.abs
import kotlin.math.hypot

/** Marks the activity that shows words over other apps. */
interface Popup

internal fun settings(context: Context) = context.getSharedPreferences("host", Context.MODE_PRIVATE)

/** The page in each window. */
private val pages = WeakHashMap<Activity, WebView>()

/** Whether the volume keys turn pages. */
internal var volumeKeys = false

/** The system gives the bridge to the app to every frame, but articles come from strangers. */
private const val NO_BRIDGE = "if (self !== top) Object.defineProperty(self, 'ipc', { value: undefined })"

/** Keys that turn pages: volume keys when the user wants that, and the page keys of e-readers. */
fun turnPage(activity: Activity, event: KeyEvent): Boolean {
    val by = when (event.keyCode) {
        KeyEvent.KEYCODE_VOLUME_DOWN -> if (volumeKeys) 1 else return false
        KeyEvent.KEYCODE_VOLUME_UP -> if (volumeKeys) -1 else return false
        KeyEvent.KEYCODE_PAGE_DOWN -> 1
        KeyEvent.KEYCODE_PAGE_UP -> -1
        else -> return false
    }
    val page = pages[activity] ?: return false
    if (event.action == KeyEvent.ACTION_DOWN) page.evaluateJavascript("window.flipPage && flipPage($by)", null)
    // The release is taken too, or the system would beep.
    return true
}

/** What every window with the interface needs. */
fun prepare(activity: Activity, webView: WebView) {
    // Sounds start after a tap in an article frame, which the page itself
    // does not count as its own user gesture.
    webView.settings.mediaPlaybackRequiresUserGesture = false
    // Android darkens the whole page after a key on a real keyboard.
    if (Build.VERSION.SDK_INT >= 26) webView.defaultFocusHighlightEnabled = false

    // The window is drawn under the system bars. Older WebViews do not tell
    // the page about them, so the space is taken here.
    val content = activity.findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { v, insets ->
        val b = insets.getInsets(
            WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime()
        )
        v.setPadding(b.left, b.top, b.right, b.bottom)
        WindowInsetsCompat.CONSUMED
    }
    // They may have been handed out before the page was ready.
    ViewCompat.requestApplyInsets(content)
    pages[activity] = webView
    if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
        WebViewCompat.addDocumentStartJavaScript(webView, NO_BRIDGE, setOf("*"))
    }
    pinch(webView)
    takeBack(activity, webView)
}

/**
 * The back button asks the page, which knows its own history better than the
 * WebView: that one skips pages opened without a touch. Called again whenever
 * the history changes, because the last handler added wins, and Tauri's own one
 * works with a single window only.
 */
fun takeBack(activity: Activity, webView: WebView) {
    (webView.tag as? OnBackPressedCallback)?.remove()
    val handler = object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() = webView.evaluateJavascript("window.goBack ? goBack() : false") {
            if (it != "true") {
                if (activity is Popup) activity.finish() else activity.moveTaskToBack(true)
            }
        }
    }
    webView.tag = handler
    (activity as ComponentActivity).onBackPressedDispatcher.addCallback(activity, handler)
}

/**
 * Two fingers may rest on different articles, and then no article sees both.
 * ScaleGestureDetector would only notice fingers that are 27 mm apart.
 */
@SuppressLint("ClickableViewAccessibility")
private fun pinch(webView: WebView) {
    val slop = ViewConfiguration.get(webView.context).scaledTouchSlop
    var start = 0f
    var taken = false
    webView.setOnTouchListener { view, e ->
        val span = if (e.pointerCount == 2) hypot(e.getX(0) - e.getX(1), e.getY(0) - e.getY(1)) else 0f
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                taken = false
                start = 0f
            }
            MotionEvent.ACTION_POINTER_DOWN -> if (!taken) start = span
            MotionEvent.ACTION_MOVE -> if (span > 0 && start > 0) {
                if (!taken && abs(span - start) > slop) {
                    taken = true
                    start = span
                    // The page must not scroll meanwhile.
                    val cancel = MotionEvent.obtain(e).apply { action = MotionEvent.ACTION_CANCEL }
                    view.onTouchEvent(cancel)
                    cancel.recycle()
                    webView.evaluateJavascript("window.pinch && pinch(0)", null)
                }
                if (taken) webView.evaluateJavascript("window.pinch && pinch(${span / start})", null)
            }
            // A finger lifted and put down again would make the size jump.
            MotionEvent.ACTION_POINTER_UP -> start = 0f
        }
        taken
    }
}

/** Height of the bar with system buttons at the bottom of the screen. */
private fun buttons(activity: Activity): Int {
    if (Build.VERSION.SDK_INT >= 30) {
        return activity.windowManager.currentWindowMetrics.windowInsets.getInsets(WindowInsets.Type.navigationBars()).bottom
    }
    val id = activity.resources.getIdentifier("navigation_bar_height", "dimen", "android")
    return if (id > 0) activity.resources.getDimensionPixelSize(id) else 0
}

/**
 * Size and place of the popup. Readers that know the ColorDict interface say
 * themselves where they want it.
 */
fun shape(activity: Activity) {
    val window = activity.window
    val intent = activity.intent
    val screen = activity.resources.displayMetrics
    val dp = screen.density
    if (intent.getBooleanExtra("EXTRA_FULLSCREEN", settings(activity).getBoolean("popupFull", false))) {
        window.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        return
    }
    val margin = (8 * dp).toInt()
    val width = intent.getIntExtra("EXTRA_WIDTH", 0).takeIf { it > 0 } ?: minOf(screen.widthPixels - 2 * margin, (560 * dp).toInt())
    val height = intent.getIntExtra("EXTRA_HEIGHT", 0).takeIf { it > 0 } ?: (screen.heightPixels * 0.62).toInt()
    val gravity = intent.getIntExtra("EXTRA_GRAVITY", 0).takeIf { it != 0 } ?: (Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL)
    val atTop = gravity and Gravity.VERTICAL_GRAVITY_MASK == Gravity.TOP
    val atLeft = gravity and Gravity.HORIZONTAL_GRAVITY_MASK == Gravity.LEFT
    window.setLayout(minOf(width, screen.widthPixels), minOf(height, screen.heightPixels))
    window.attributes = window.attributes.apply {
        this.gravity = gravity
        x = intent.getIntExtra(if (atLeft) "EXTRA_MARGIN_LEFT" else "EXTRA_MARGIN_RIGHT", 0)
        y = intent.getIntExtra(if (atTop) "EXTRA_MARGIN_TOP" else "EXTRA_MARGIN_BOTTOM", margin) +
            // Above the buttons of the system, whose colour a small window cannot choose.
            if (atTop) 0 else buttons(activity)
        dimAmount = 0.35f
    }
    window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
    window.setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
    activity.setFinishOnTouchOutside(true)
    window.decorView.outlineProvider = object : ViewOutlineProvider() {
        override fun getOutline(view: View, outline: Outline) = outline.setRoundRect(0, 0, view.width, view.height, 24 * dp)
    }
    window.decorView.clipToOutline = true
}
