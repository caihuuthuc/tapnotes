package io.tapnotes.app

import androidx.lifecycle.Lifecycle.State
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry

/** An app that a test leaves and comes back to, by its `lifecycle.currentState`. */
class TestApp : LifecycleOwner {
    override val lifecycle = LifecycleRegistry.createUnsafe(this).apply { currentState = State.RESUMED }
}
