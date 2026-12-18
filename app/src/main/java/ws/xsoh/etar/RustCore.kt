package ws.xsoh.etar

import android.util.Log

object RustCore {
    private const val LOG_TAG = "JMKalenderRust"

    @Volatile
    var isLoaded: Boolean = false
        private set

    init {
        try {
            System.loadLibrary("rust_core")
            isLoaded = true
            Log.i(LOG_TAG, "librust_core.so loaded successfully")
        } catch (t: Throwable) {
            Log.e(LOG_TAG, "Failed to load librust_core.so", t)
        }
    }

    @JvmStatic
    external fun isValidRrule(rrule: String): Boolean

    @JvmStatic
    external fun countIcsEvents(icsText: String): Int

    @JvmStatic
    external fun expandRrule(dtstart: String, rrule: String, maxOccurrences: Int): Array<String>

    @JvmStatic
    fun ensureLoaded(): Boolean = isLoaded

    fun safeIsValidRrule(rrule: String): Boolean =
        if (isLoaded) try { isValidRrule(rrule) } catch (_: Throwable) { false } else false

    fun safeCountIcsEvents(icsText: String): Int =
        if (isLoaded) try { countIcsEvents(icsText) } catch (_: Throwable) { 0 } else 0

    fun safeExpandRrule(dtstart: String, rrule: String, maxOccurrences: Int = 32): Array<String> =
        if (isLoaded) {
            try {
                expandRrule(dtstart, rrule, maxOccurrences)
            } catch (_: Throwable) {
                emptyArray()
            }
        } else {
            emptyArray()
        }
}
