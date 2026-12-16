async fn run(listener: Listener, app: Router) {
    axum::serve(listener, app)
        .with_graceful_shutdown(stop())
        .await
        .unwrap();
}
