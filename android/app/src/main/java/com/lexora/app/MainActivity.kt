package com.lexora.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.lifecycle.viewmodel.compose.viewModel
import com.lexora.app.ui.LexoraAppRoot
import com.lexora.app.ui.LexoraTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            LexoraTheme {
                val vm: LexoraViewModel = viewModel()
                LexoraAppRoot(viewModel = vm)
            }
        }
    }
}
