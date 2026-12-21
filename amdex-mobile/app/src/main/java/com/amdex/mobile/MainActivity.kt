package com.amdex.mobile

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Color
import android.os.Bundle
import android.view.View
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import androidx.appcompat.app.AppCompatActivity
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

class MainActivity : AppCompatActivity() {
    private lateinit var root: FrameLayout
    private lateinit var uiWeb: WebView
    private var accountWeb: WebView? = null
    private val accountViews = mutableMapOf<String, WebView>()

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        root = FrameLayout(this)
        root.setBackgroundColor(Color.parseColor("#FFFDF9"))
        setContentView(root)

        uiWeb = WebView(this)
        uiWeb.settings.javaScriptEnabled = true
        uiWeb.settings.domStorageEnabled = true
        uiWeb.webViewClient = WebViewClient()
        uiWeb.webChromeClient = WebChromeClient()
        uiWeb.addJavascriptInterface(Bridge(this), "AmdexNative")
        root.addView(uiWeb, FrameLayout.LayoutParams(-1, -1))
        uiWeb.loadUrl("file:///android_asset/www/index.html")
    }

    @SuppressLint("SetJavaScriptEnabled")
    fun openAccount(id: String, url: String) {
        runOnUiThread {
            accountWeb?.visibility = View.GONE
            var wv = accountViews[id]
            if (wv == null) {
                wv = WebView(this)
                if (WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) {
                    try { WebViewCompat.setProfile(wv, "amdex_$id") } catch (_: Exception) {}
                }
                wv.settings.javaScriptEnabled = true
                wv.settings.domStorageEnabled = true
                wv.settings.mediaPlaybackRequiresUserGesture = false
                wv.settings.userAgentString =
                    "Mozilla/5.0 (Linux; Android 13; Mobile) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36"
                wv.webViewClient = WebViewClient()
                wv.webChromeClient = WebChromeClient()
                root.addView(wv, FrameLayout.LayoutParams(-1, -1))
                accountViews[id] = wv
                wv.loadUrl(url)
            }
            accountWeb = wv
            wv.visibility = View.VISIBLE
            wv.bringToFront()
        }
    }

    fun closeAccount() {
        runOnUiThread {
            accountWeb?.visibility = View.GONE
            accountWeb = null
            uiWeb.bringToFront()
            uiWeb.evaluateJavascript("window.amdexOnAccountClosed && window.amdexOnAccountClosed()", null)
        }
    }

    fun deleteAccountData(id: String) {
        runOnUiThread {
            accountViews.remove(id)?.let { wv ->
                root.removeView(wv)
                wv.destroy()
            }
            if (WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) {
                try {
                    androidx.webkit.ProfileStore.getInstance().getProfile("amdex_$id")?.let { p ->
                        p.cookieManager.removeAllCookies(null)
                        p.webStorage.deleteAllData()
                    }
                } catch (_: Exception) {}
            }
        }
    }

    override fun onBackPressed() {
        val wv = accountWeb
        if (wv != null && wv.visibility == View.VISIBLE) {
            if (wv.canGoBack()) wv.goBack() else closeAccount()
        } else if (uiWeb.canGoBack()) {
            uiWeb.goBack()
        } else {
            super.onBackPressed()
        }
    }

    inner class Bridge(private val ctx: Context) {
        private val prefs = ctx.getSharedPreferences("amdex_mobile", Context.MODE_PRIVATE)

        @JavascriptInterface
        fun openAccount(id: String, url: String) = this@MainActivity.openAccount(id, url)

        @JavascriptInterface
        fun closeAccount() = this@MainActivity.closeAccount()

        @JavascriptInterface
        fun deleteAccountData(id: String) = this@MainActivity.deleteAccountData(id)

        @JavascriptInterface
        fun saveData(key: String, value: String) {
            prefs.edit().putString(key, value).apply()
        }

        @JavascriptInterface
        fun loadData(key: String): String = prefs.getString(key, "") ?: ""

        @JavascriptInterface
        fun profilesSupported(): Boolean =
            WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)
    }
}
