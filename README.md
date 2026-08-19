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

Эти же Program ID используются в localnet и Devnet. Обе программы развёрнуты в Devnet, ссылки на подтверждённые транзакции — в разделе [Devnet](#devnet).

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

Последняя команда создаёт три тестовых токена.

### Развёрнутые программы

| Программа | Program ID | Explorer |
| --- | --- | --- |
| Oracle | `DCTTTsz7sXgmVBYBU5N7658WHTsQfayWBduqqNJLmE1o` | [обзор](https://explorer.solana.com/address/DCTTTsz7sXgmVBYBU5N7658WHTsQfayWBduqqNJLmE1o?cluster=devnet) |
| Minter | `7gpL4JnvD7LHsSnQ7C3dHp2dF76Eidsxns5dQ4KVaRSs` | [обзор](https://explorer.solana.com/address/7gpL4JnvD7LHsSnQ7C3dHp2dF76Eidsxns5dQ4KVaRSs?cluster=devnet) |

Upgrade authority обеих программ — `7T9fxDnYoa7zqXA7tqvgN4j8x4ZeYhxmPSfKd46iG7UE`.

### PDA

| Аккаунт | Адрес | Seeds |
| --- | --- | --- |
| Oracle State | `DPmr6FNtmoQEZoYDec95G4wAWGv9meKGZVSbXMSEScgH` | `["oracle"]` |
| Minter Config | `GfiZg8FAgCxPvN2vDjdK339T3rkUd7vTCu2nttjHc2rr` | `["config"]` |

### Транзакции деплоя

- Oracle: [`u5JDAeAH…HpBrVgK`](https://explorer.solana.com/tx/u5JDAeAHRbxsR6sXS3ghoBCQCUNcLuWZew2qjU4WFPd7A9w6nnzrC4anTKH4zkzBdM1vtuxC7HA8TV9zHpBrVgK?cluster=devnet)
- Minter: [`4PJopJNA…nHJfc2JH`](https://explorer.solana.com/tx/4PJopJNAhAMnSHPqF3FGSARLpsLBSy1CfLaLfMPQdyi2wjDeSdo62sd2cGEjqmSqnPoDNJkZeA1LkG8qnHJfc2JH?cluster=devnet)

### Транзакции инициализации

- Oracle initialize: [`5KHhJrot…1XoHmq1b`](https://explorer.solana.com/tx/5KHhJrot6q2yPNfjipGQEPzFsFaiq4oMEF5Q12EioGsLcrBVYNYyemU3BdF6ddJzmpmS52RromsEz3s31XoHmq1b?cluster=devnet)
- Minter initialize: [`ndDoJuk1…M6ZXpaW`](https://explorer.solana.com/tx/ndDoJuk1XZDSx9SES3Zhv434KtB4VSgvkrJYorWbYbK77uarqZNBkHrZtBbMPVXUn6noGXQEdnRhbfAoM6ZXpaW?cluster=devnet)

### Успешные транзакции создания токенов

| # | Mint | Транзакция |
| --- | --- | --- |
| 1 | [`EBw7yBnFeKxGSkfuxWu3ySWqCuVU4Ed3XxwWAFEG7ViQ`](https://explorer.solana.com/address/EBw7yBnFeKxGSkfuxWu3ySWqCuVU4Ed3XxwWAFEG7ViQ?cluster=devnet) | [`3V93b8WA…HCjHZaH`](https://explorer.solana.com/tx/3V93b8WAd5G2faBncVmun28VXWLWFAyMZJVW9r6QSMhPksgMkgFYGh1vmEfVp2nVPidSnJj1NrSCg5kzHHCjHZaH?cluster=devnet) |
| 2 | [`BhNhVizrWWDB89vc5YQ5zc65r9sFz7sUWF7Uean5RweM`](https://explorer.solana.com/address/BhNhVizrWWDB89vc5YQ5zc65r9sFz7sUWF7Uean5RweM?cluster=devnet) | [`5PzBCFSv…pjSp39mG`](https://explorer.solana.com/tx/5PzBCFSvshfWARaPgevwRD8555YLPN4bDae7qHnq9Gx8pKRbgjtViQxCXedvbw8aEVjviR3AfQPzNkPSpjSp39mG?cluster=devnet) |
| 3 | [`CnktYU4uAeBYfE6HBC38P6FXEHgstNBRXrEGTcs7QXZb`](https://explorer.solana.com/address/CnktYU4uAeBYfE6HBC38P6FXEHgstNBRXrEGTcs7QXZb?cluster=devnet) | [`5SfVRffn…usWu81PL`](https://explorer.solana.com/tx/5SfVRffnBRQtyNqXuVXudXbV2trwUrzkpZh4JfNfU7i2Pp6Cm5V51ooWjdpsjuSvSYbzV82jYMmrQnf9usWu81PL?cluster=devnet) |

Все три токена созданы через CPI к SPL Token Program: программа создаёт Mint, ATA получателя и списывает комиссию, рассчитанную по цене из oracle.
