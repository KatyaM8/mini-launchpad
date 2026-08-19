# Mini Launchpad

Учебный проект модуля 7. Он объединяет oracle с ценой SOL и minter для создания SPL-токенов.

## Возможности

- хранение цены SOL в PDA oracle;
- обновление цены только авторизованным владельцем;
- проверка свежести цены перед созданием токена;
- создание Mint и ATA через CPI к SPL Token Program;
- расчёт комиссии с помощью checked math;
- негативные LiteSVM-тесты для неверного владельца и устаревшей цены.

## Адреса

- Oracle Program ID: `DCTTTsz7sXgmVBYBU5N7658WHTsQfayWBduqqNJLmE1o`
- Minter Program ID: `7gpL4JnvD7LHsSnQ7C3dHp2dF76Eidsxns5dQ4KVaRSs`
- Oracle State PDA: `DPmr6FNtmoQEZoYDec95G4wAWGv9meKGZVSbXMSEScgH`
- Minter Config PDA: `GfiZg8FAgCxPvN2vDjdK339T3rkUd7vTCu2nttjHc2rr`

Эти же Program ID используются в localnet и Devnet. Ссылки на подтверждённые Devnet-транзакции будут добавлены после деплоя.

## Запуск в localnet

Для проекта нужны WSL/Ubuntu, Rust, Solana CLI 2.3.0, Anchor CLI 0.32.1, Node.js и Yarn.

Один раз установите зависимости:

```bash
make install
```

Запустите локальный валидатор в отдельном терминале и не закрывайте его:

```bash
make validator
```

В основном терминале выполните:

```bash
make build
make deploy
make init
```

Затем можно запустить backend и frontend в отдельных терминалах:

```bash
make backend
make frontend
```

Перед запуском backend скопируйте `backend/.env.example` в `backend/.env` и укажите выведенный командой `make init` адрес `ORACLE_STATE_PUBKEY`.

## Тесты

```bash
make test
```

Тесты выполняются в LiteSVM и не требуют запущенного локального валидатора.

## Devnet

Команды для финального развёртывания:

```bash
make deploy-devnet
make init-devnet
make create-devnet-tokens
```

Последняя команда создаёт три тестовых токена. После успешного выполнения ссылки на транзакции будут записаны в этот раздел.
