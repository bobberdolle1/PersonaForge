use persona_forge::db::{find_similar_chunks, save_embedding};
use sqlx::sqlite::SqlitePoolOptions;

// bincode 1.3's legacy encoding for vec![1.0_f64, -0.5]: a u64 length
// followed by the little-endian bytes of the two f64 values.
const LEGACY_EMBEDDING: [u8; 24] = [
    2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 63, 0, 0, 0, 0, 0, 0, 224, 191,
];

#[tokio::test]
async fn legacy_memory_embeddings_round_trip_in_sqlite() -> anyhow::Result<()> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    let message_id = sqlx::query(
        "INSERT INTO messages (message_id, chat_id, sent_at) VALUES (1, 42, CURRENT_TIMESTAMP)",
    )
    .execute(&pool)
    .await?
    .last_insert_rowid();
    sqlx::query("INSERT INTO memory_chunks (message_id, chunk_text, embedding) VALUES (?, ?, ?)")
        .bind(message_id)
        .bind("legacy chunk")
        .bind(LEGACY_EMBEDDING.as_slice())
        .execute(&pool)
        .await?;

    let embedding = [1.0, -0.5];
    assert_eq!(
        find_similar_chunks(&pool, 42, &embedding, 1).await?,
        vec!["legacy chunk"]
    );
    save_embedding(&pool, message_id, "new chunk", &embedding).await?;
    let stored: Vec<u8> =
        sqlx::query_scalar("SELECT embedding FROM memory_chunks WHERE chunk_text = 'new chunk'")
            .fetch_one(&pool)
            .await?;
    assert_eq!(stored, LEGACY_EMBEDDING);
    Ok(())
}
