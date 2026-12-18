package dev.omnilet.demo;

import android.app.Activity;
import android.os.Bundle;
import android.util.Log;

public class MainActivity extends Activity {
    private ContainerView containerView;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        containerView = new ContainerView(this);
        setContentView(containerView);
        Log.i(ContainerView.TAG, "abiVersion=" + OmniLetJni.nativeAbiVersion());
        containerView.attach(this);
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (containerView != null) {
            containerView.foreground();
        }
    }

    @Override
    protected void onPause() {
        if (containerView != null) {
            containerView.background();
        }
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        if (containerView != null) {
            containerView.destroyContainer();
        }
        super.onDestroy();
    }
}
