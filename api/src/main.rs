use std::sync::Arc;

use api::modules::{
    auth::{
        handler::AuthHandlerImpl,
        repository::{
            allowed_user::AllowedUserRepositoryImpl, google::GoogleTokenVerifierImpl,
            user::UserRepositoryImpl,
        },
        AuthState,
    },
    finance::{
        handler::{
            balance_check::BalanceCheckHandlerImpl as FinanceBalanceCheckHandlerImpl,
            debt::DebtHandlerImpl as FinanceDebtHandlerImpl,
            income::IncomeHandlerImpl as FinanceIncomeHandlerImpl,
            list::ListHandlerImpl as FinanceListHandlerImpl,
            payment::PaymentHandlerImpl as FinancePaymentHandlerImpl,
        },
        repository::{
            balance_check::BalanceCheckRepositoryImpl as FinanceBalanceCheckRepositoryImpl,
            debt::DebtRepositoryImpl as FinanceDebtRepositoryImpl,
            income::IncomeRepositoryImpl as FinanceIncomeRepositoryImpl,
            list::ListRepositoryImpl as FinanceListRepositoryImpl,
            payment::PaymentRepositoryImpl as FinancePaymentRepositoryImpl,
        },
        FinanceState,
    },
    finance_manager::{
        handler::{
            debt::{invoice::InvoiceHandlerImpl, DebtHandlerImpl},
            financial_instrument::FinancialInstrumentHandlerImpl,
            income::IncomeHandlerImpl,
            payment::PaymentHandlerImpl,
            pubsub::PubSubHandlerImpl,
        },
        repository::{
            debt::{
                installment::InstallmentRepositoryImpl, invoice::InvoiceRepositoryImpl,
                DebtRepositoryImpl,
            },
            financial_instrument::FinancialInstrumentRepositoryImpl,
            income::IncomeRepositoryImpl,
            payment::PaymentRepositoryImpl,
            recurrence::RecurrenceRepositoryImpl,
        },
        FinanceManagerState,
    },
    matchmaking::{
        handler::{
            matches::MatchHandlerImpl, player::PlayerHandlerImpl, session::SessionHandlerImpl,
            team::TeamHandlerImpl,
        },
        repository::{
            matches::MatchRepositoryImpl, player::PlayerRepositoryImpl,
            queue::SessionQueueRepositoryImpl, session::SessionRepositoryImpl,
            team::TeamRepositoryImpl,
        },
        MatchmakingState,
    },
    routes::{self, AppState},
    tasks::{
        handler::{list::TaskListHandlerImpl, task::TaskHandlerImpl},
        repository::{list::TaskListRepositoryImpl, task::TaskRepositoryImpl},
        TasksState,
    },
};
use axum::Router;
use database::DbPool;
use sqlx::{Pool, Postgres};

#[tokio::main]
async fn main() {
    let db_conection = DbPool::new().await;
    let pool = db_conection.get_connection();

    let pubsub = build_pubsub(pool);

    // Build handlers
    let payment_handler = build_payment_handler(pool, &pubsub);
    let debt_handler = build_debt_handler(pool);
    let invoice_handler = build_invoice_handler(pool);
    let financial_instrument_handler = build_financial_instrument_handler(pool);
    let income_handler = build_income_handler(pool);

    // Build states
    let finance_manager_state = FinanceManagerState {
        payment_handler: Arc::new(payment_handler.clone()),
        debt_handler: Arc::new(debt_handler.clone()),
        invoice_handler: Arc::new(invoice_handler),
        financial_instrument_handler: Arc::new(financial_instrument_handler.clone()),
        income_handler: Arc::new(income_handler.clone()),
    };

    let finance_balance_check_handler = build_finance_balance_check_handler(pool);
    let finance_debt_handler = build_finance_debt_handler(pool);
    let finance_income_handler = build_finance_income_handler(pool);
    let finance_list_handler = build_finance_list_handler(pool);
    let finance_payment_handler = build_finance_payment_handler(pool);
    let finance_state = FinanceState {
        balance_check_handler: Arc::new(finance_balance_check_handler),
        debt_handler: Arc::new(finance_debt_handler),
        income_handler: Arc::new(finance_income_handler),
        list_handler: Arc::new(finance_list_handler),
        payment_handler: Arc::new(finance_payment_handler),
    };

    let auth_handler = build_auth_handler(pool);
    let auth_state = AuthState {
        auth_handler: Arc::new(auth_handler),
    };

    let matchmaking_state = build_matchmaking_state(pool);
    let tasks_state = build_tasks_state(pool);

    let app_state = AppState {
        finance_manager_state: Arc::new(finance_manager_state),
        finance_state: Arc::new(finance_state),
        auth_state: Arc::new(auth_state),
        matchmaking_state: Arc::new(matchmaking_state),
        tasks_state: Arc::new(tasks_state),
    };

    let app: Router = routes::configure_services().with_state(app_state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let url = format!("0.0.0.0:{}", port);

    let listener = tokio::net::TcpListener::bind(url).await.unwrap();
    axum::serve(listener, app).await.unwrap();

    db_conection.close().await;
}

fn build_pubsub(pool: &Pool<Postgres>) -> PubSubHandlerImpl {
    PubSubHandlerImpl {
        debt_repository: Arc::new(DebtRepositoryImpl::new(pool)),
        installment_repository: Arc::new(InstallmentRepositoryImpl::new(pool)),
    }
}

fn build_payment_handler(pool: &Pool<Postgres>, pubsub: &PubSubHandlerImpl) -> PaymentHandlerImpl {
    PaymentHandlerImpl {
        payment_repository: Arc::new(PaymentRepositoryImpl::new(pool)),
        debt_repository: Arc::new(DebtRepositoryImpl::new(pool)),
        financial_instrument_repository: Arc::new(FinancialInstrumentRepositoryImpl::new(pool)),
        pubsub: Arc::new(pubsub.clone()),
    }
}

fn build_debt_handler(pool: &Pool<Postgres>) -> DebtHandlerImpl {
    DebtHandlerImpl {
        debt_repository: Arc::new(DebtRepositoryImpl::new(pool)),
        installment_repository: Arc::new(InstallmentRepositoryImpl::new(pool)),
        recurrence_repository: Arc::new(RecurrenceRepositoryImpl::new(pool)),
    }
}

fn build_finance_balance_check_handler(pool: &Pool<Postgres>) -> FinanceBalanceCheckHandlerImpl {
    FinanceBalanceCheckHandlerImpl {
        balance_check_repository: Arc::new(FinanceBalanceCheckRepositoryImpl::new(pool)),
    }
}

fn build_finance_debt_handler(pool: &Pool<Postgres>) -> FinanceDebtHandlerImpl {
    FinanceDebtHandlerImpl {
        debt_repository: Arc::new(FinanceDebtRepositoryImpl::new(pool)),
    }
}

fn build_finance_income_handler(pool: &Pool<Postgres>) -> FinanceIncomeHandlerImpl {
    FinanceIncomeHandlerImpl {
        income_repository: Arc::new(FinanceIncomeRepositoryImpl::new(pool)),
    }
}

fn build_finance_list_handler(pool: &Pool<Postgres>) -> FinanceListHandlerImpl {
    FinanceListHandlerImpl {
        list_repository: Arc::new(FinanceListRepositoryImpl::new(pool)),
    }
}

fn build_finance_payment_handler(pool: &Pool<Postgres>) -> FinancePaymentHandlerImpl {
    FinancePaymentHandlerImpl {
        debt_repository: Arc::new(FinanceDebtRepositoryImpl::new(pool)),
        payment_repository: Arc::new(FinancePaymentRepositoryImpl::new(pool)),
    }
}

fn build_invoice_handler(pool: &Pool<Postgres>) -> InvoiceHandlerImpl {
    InvoiceHandlerImpl {
        invoice_repository: Arc::new(InvoiceRepositoryImpl::new(pool)),
    }
}

fn build_financial_instrument_handler(pool: &Pool<Postgres>) -> FinancialInstrumentHandlerImpl {
    FinancialInstrumentHandlerImpl {
        financial_instrument_repository: Arc::new(FinancialInstrumentRepositoryImpl::new(pool)),
    }
}

fn build_income_handler(pool: &Pool<Postgres>) -> IncomeHandlerImpl {
    IncomeHandlerImpl {
        income_repository: Arc::new(IncomeRepositoryImpl::new(pool)),
    }
}

fn build_matchmaking_state(pool: &Pool<Postgres>) -> MatchmakingState {
    let player_repository = Arc::new(PlayerRepositoryImpl::new(pool));
    let session_repository = Arc::new(SessionRepositoryImpl::new(pool));
    let team_repository = Arc::new(TeamRepositoryImpl::new(pool));
    let match_repository = Arc::new(MatchRepositoryImpl::new(pool));
    let session_queue_repository = Arc::new(SessionQueueRepositoryImpl::new(pool));

    let team_handler = Arc::new(TeamHandlerImpl {
        team_repository: team_repository.clone(),
        session_repository: session_repository.clone(),
        player_repository: player_repository.clone(),
        match_repository: match_repository.clone(),
        session_queue_repository: session_queue_repository.clone(),
    });

    MatchmakingState {
        player_handler: Arc::new(PlayerHandlerImpl {
            player_repository: player_repository.clone(),
        }),
        session_handler: Arc::new(SessionHandlerImpl {
            session_repository: session_repository.clone(),
            session_queue_repository,
            player_repository: player_repository.clone(),
            team_repository,
            match_repository: match_repository.clone(),
        }),
        team_handler: team_handler.clone(),
        match_handler: Arc::new(MatchHandlerImpl {
            match_repository,
            session_repository,
            team_handler,
        }),
    }
}

fn build_tasks_state(pool: &Pool<Postgres>) -> TasksState {
    let list_repository = Arc::new(TaskListRepositoryImpl::new(pool));

    TasksState {
        list_handler: Arc::new(TaskListHandlerImpl {
            list_repository: list_repository.clone(),
        }),
        task_handler: Arc::new(TaskHandlerImpl {
            task_repository: Arc::new(TaskRepositoryImpl::new(pool)),
            list_repository,
        }),
    }
}

fn build_auth_handler(pool: &Pool<Postgres>) -> AuthHandlerImpl {
    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let google_client_id = std::env::var("GOOGLE_CLIENT_ID").expect("GOOGLE_CLIENT_ID must be set");

    AuthHandlerImpl {
        user_repository: Arc::new(UserRepositoryImpl::new(pool)),
        allowed_user_repository: Arc::new(AllowedUserRepositoryImpl::new(pool)),
        google_token_verifier: Arc::new(GoogleTokenVerifierImpl::new(google_client_id)),
        jwt_secret,
    }
}
