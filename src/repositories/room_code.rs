use cfg_if::cfg_if;
use leptos::server;

cfg_if! {
if #[cfg(feature = "ssr")] {

    use async_trait::async_trait;
    use rand::Rng;
    use sqlx::{Postgres, Transaction};

    use crate::{
        common::{
            error::{
                BusinessLogicError, BusinessLogicErrorKind, DbError, DbResultMultiple, DbResultSingle,
            },
            DbCreate, DbDelete, DbPoolHandler, DbReadOne, DbRepository, PoolHandler,
        },
        models::{RoomCode, RoomCodeCreate, RoomCodeDelete, RoomCodeGetByCode},
    };

    pub struct RoomCodeRepository {
        pool_handler: PoolHandler,
    }

    impl RoomCodeRepository {
        /// Function which generates new unique room code
        ///
        /// # Params
        /// - `transaction_handle` mutable reference to an ongoing transaction
        ///
        /// # Returns
        /// - `String`: on successful connection and retrieval
        /// - `Err(_)`: otherwise
        pub async fn generate_new_room_code<'a>(
            transaction_handle: &mut Transaction<'a, Postgres>,
        ) -> DbResultSingle<i16> {
            let room_codes: Vec<RoomCode> = sqlx::query_as(
                r#"
                    SELECT * FROM RoomCode
                "#,
            )
            .fetch_all(transaction_handle.as_mut())
            .await
            .map_err(|_| {
                DbError::from(BusinessLogicError::new(
                    BusinessLogicErrorKind::GetRoomCodesError,
                ))
            })?;

            let mut counter = 1;
            let mut generator = rand::thread_rng();
            let mut generated_room_code = generator.gen_range(1000..=9999);

            while room_codes
                .iter()
                .any(|room_code| room_code.room_code == generated_room_code)
            {
                if counter >= 3 {
                    return Err(DbError::from(BusinessLogicError::new(
                        BusinessLogicErrorKind::GenerateRoomCodeError,
                    )));
                }

                generated_room_code = generator.gen_range(1000..=9999);
                counter += 1;
            }

            Ok(generated_room_code)
        }
    }

    #[async_trait]
    impl DbRepository for RoomCodeRepository {
        #[inline]
        fn new(pool_handler: PoolHandler) -> Self {
            Self { pool_handler }
        }

        #[inline]
        async fn disconnect(&mut self) -> () {
            self.pool_handler.disconnect().await;
        }
    }

    #[async_trait]
    impl DbCreate<RoomCodeCreate, RoomCode> for RoomCodeRepository {
        /// Create a new user with the specified data
        async fn create(&mut self, data: &RoomCodeCreate) -> DbResultSingle<RoomCode> {
            let mut tx = self.pool_handler.pool.begin().await?;

            let room_code = Self::generate_new_room_code(&mut tx).await?;

            let created_room_code: RoomCode = sqlx::query_as(
                r#"
                    INSERT INTO RoomCode (room_code, ip_address)
                    VALUES ($1, $2)
                    RETURNING *
                "#,
            )
            .bind(&room_code)
            .bind(&data.ip_address)
            .fetch_one(tx.as_mut())
            .await
            .map_err(|_| {
                DbError::from(BusinessLogicError::new(
                    BusinessLogicErrorKind::CreateRoomCodeError,
                ))
            })?;

            tx.commit().await?;

            Ok(created_room_code)
        }
    }

    #[async_trait]
    impl DbDelete<RoomCodeDelete, RoomCode> for RoomCodeRepository {
        /// Delete the user if we know their id (we're logged in as that user)
        async fn delete(&mut self, params: &RoomCodeDelete) -> DbResultMultiple<RoomCode> {
            sqlx::query_as(
                r#"
                    DELETE FROM RoomCode
                    WHERE id = $1
                    RETURNING *
                "#,
            )
            .bind(params.id)
            .fetch_all(&*self.pool_handler.pool)
            .await
            .map_err(|_| {
                DbError::from(BusinessLogicError::new(
                    BusinessLogicErrorKind::DeleteRoomCodeError,
                ))
            })
        }
    }

    #[async_trait]
    impl DbReadOne<RoomCodeGetByCode, RoomCode> for RoomCodeRepository {
        async fn read_one(&mut self, params: &RoomCodeGetByCode) -> DbResultSingle<RoomCode> {
            sqlx::query_as(
                r#"
                    SELECT * FROM RoomCode
                    WHERE room_code = $1
                "#,
            )
            .bind(&params.room_code)
            .fetch_one(&*self.pool_handler.pool)
            .await
            .map_err(|_| {
                DbError::from(BusinessLogicError::new(
                    BusinessLogicErrorKind::GetRoomCodeError,
                ))
            })
        }
    }
}
}
