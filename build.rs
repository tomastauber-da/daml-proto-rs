// Copyright (c) 2026 Digital Asset (Switzerland) GmbH and/or its affiliates. All rights reserved.
// SPDX-License-Identifier: Apache-2.0

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Compile all protos together so prost generates correct relative paths
    tonic_prost_build::configure()
        .build_client(true)
        .build_server(false)
        .compile_protos(
            &[
                "proto/google/rpc/status.proto",
                "proto/com/daml/ledger/api/v2/event_query_service.proto",
                "proto/com/daml/ledger/api/v2/package_service.proto",
                "proto/com/daml/ledger/api/v2/admin/user_management_service.proto",
                "proto/com/daml/ledger/api/v2/admin/package_management_service.proto",
                "proto/com/daml/ledger/api/v2/admin/participant_pruning_service.proto",
                "proto/com/daml/ledger/api/v2/admin/party_management_service.proto",
                "proto/com/daml/ledger/api/v2/admin/identity_provider_config_service.proto",
                "proto/com/daml/ledger/api/v2/admin/command_inspection_service.proto",
                "proto/com/daml/ledger/api/v2/version_service.proto",
                "proto/com/daml/ledger/api/v2/testing/time_service.proto",
                "proto/com/daml/ledger/api/v2/interactive/interactive_submission_service.proto",
                "proto/com/daml/ledger/api/v2/command_completion_service.proto",
                "proto/com/daml/ledger/api/v2/command_service.proto",
                "proto/com/daml/ledger/api/v2/update_service.proto",
                "proto/com/daml/ledger/api/v2/state_service.proto",
                "proto/com/daml/ledger/api/v2/command_submission_service.proto",
            ],
            &["proto"],
        )?;
    Ok(())
}
