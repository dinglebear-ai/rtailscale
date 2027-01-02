---
title: "Tailscale API coverage"
created: 2027-01-01
updated: 2027-01-02
---

# Tailscale API coverage

Every tool, the address it uses in [Tailscale's web API](https://api.tailscale.com/api/v2), and what it needs. A tool that needs `confirm` changes something.

This page is made by `scripts/tailscale-catalog.py`. Don't edit it by hand.

| Tool | Address | What it needs |
|---|---|---|
| `tailscale_list_tailnet_devices` | `GET /tailnet/{tailnet}/devices` |  |
| `tailscale_batch_update_custom_device_posture_attributes` | `PATCH /tailnet/{tailnet}/device-attributes` | body, confirm |
| `tailscale_get_device` | `GET /device/{deviceId}` | deviceId |
| `tailscale_delete_device` | `DELETE /device/{deviceId}` | deviceId, confirm |
| `tailscale_expire_device_key` | `POST /device/{deviceId}/expire` | deviceId, confirm |
| `tailscale_list_device_routes` | `GET /device/{deviceId}/routes` | deviceId |
| `tailscale_set_device_routes` | `POST /device/{deviceId}/routes` | deviceId, body, confirm |
| `tailscale_authorize_device` | `POST /device/{deviceId}/authorized` | deviceId, body, confirm |
| `tailscale_set_device_name` | `POST /device/{deviceId}/name` | deviceId, body, confirm |
| `tailscale_set_device_tags` | `POST /device/{deviceId}/tags` | deviceId, body, confirm |
| `tailscale_update_device_key` | `POST /device/{deviceId}/key` | deviceId, body, confirm |
| `tailscale_set_device_ip` | `POST /device/{deviceId}/ip` | deviceId, body, confirm |
| `tailscale_get_device_posture_attributes` | `GET /device/{deviceId}/attributes` | deviceId |
| `tailscale_set_custom_device_posture_attributes` | `POST /device/{deviceId}/attributes/{attributeKey}` | deviceId, attributeKey, body, confirm |
| `tailscale_delete_custom_device_posture_attributes` | `DELETE /device/{deviceId}/attributes/{attributeKey}` | deviceId, attributeKey, confirm |
| `tailscale_list_device_invites` | `GET /device/{deviceId}/device-invites` | deviceId |
| `tailscale_create_device_invites` | `POST /device/{deviceId}/device-invites` | deviceId, body, confirm |
| `tailscale_list_user_invites` | `GET /tailnet/{tailnet}/user-invites` |  |
| `tailscale_create_user_invites` | `POST /tailnet/{tailnet}/user-invites` | body, confirm |
| `tailscale_get_user_invite` | `GET /user-invites/{userInviteId}` | userInviteId |
| `tailscale_delete_user_invite` | `DELETE /user-invites/{userInviteId}` | userInviteId, confirm |
| `tailscale_resend_user_invite` | `POST /user-invites/{userInviteId}/resend` | userInviteId, confirm |
| `tailscale_get_device_invite` | `GET /device-invites/{deviceInviteId}` | deviceInviteId |
| `tailscale_delete_device_invite` | `DELETE /device-invites/{deviceInviteId}` | deviceInviteId, confirm |
| `tailscale_resend_device_invite` | `POST /device-invites/{deviceInviteId}/resend` | deviceInviteId, confirm |
| `tailscale_list_configuration_audit_logs` | `GET /tailnet/{tailnet}/logging/configuration` | start, end |
| `tailscale_list_network_flow_logs` | `GET /tailnet/{tailnet}/logging/network` | start, end |
| `tailscale_get_log_streaming_status` | `GET /tailnet/{tailnet}/logging/{logType}/stream/status` | logType |
| `tailscale_get_log_streaming_configuration` | `GET /tailnet/{tailnet}/logging/{logType}/stream` | logType |
| `tailscale_disable_log_streaming` | `DELETE /tailnet/{tailnet}/logging/{logType}/stream` | logType, confirm |
| `tailscale_list_dns_nameservers` | `GET /tailnet/{tailnet}/dns/nameservers` |  |
| `tailscale_set_dns_nameservers` | `POST /tailnet/{tailnet}/dns/nameservers` | body, confirm |
| `tailscale_get_dns_preferences` | `GET /tailnet/{tailnet}/dns/preferences` |  |
| `tailscale_set_dns_preferences` | `POST /tailnet/{tailnet}/dns/preferences` | body, confirm |
| `tailscale_list_dns_search_paths` | `GET /tailnet/{tailnet}/dns/searchpaths` |  |
| `tailscale_set_dns_search_paths` | `POST /tailnet/{tailnet}/dns/searchpaths` | body, confirm |
| `tailscale_get_split_dns` | `GET /tailnet/{tailnet}/dns/split-dns` |  |
| `tailscale_update_split_dns` | `PATCH /tailnet/{tailnet}/dns/split-dns` | body, confirm |
| `tailscale_set_split_dns` | `PUT /tailnet/{tailnet}/dns/split-dns` | body, confirm |
| `tailscale_get_dns_configuration` | `GET /tailnet/{tailnet}/dns/configuration` |  |
| `tailscale_set_dns_configuration` | `POST /tailnet/{tailnet}/dns/configuration` | body, confirm |
| `tailscale_list_tailnet_keys` | `GET /tailnet/{tailnet}/keys` | all |
| `tailscale_get_key` | `GET /tailnet/{tailnet}/keys/{keyId}` | keyId |
| `tailscale_delete_key` | `DELETE /tailnet/{tailnet}/keys/{keyId}` | keyId, confirm |
| `tailscale_set_key` | `PUT /tailnet/{tailnet}/keys/{keyId}` | keyId, body, confirm |
| `tailscale_get_policy_file` | `GET /tailnet/{tailnet}/acl` |  |
| `tailscale_set_policy_file` | `POST /tailnet/{tailnet}/acl` | ifMatch, body, confirm |
| `tailscale_preview_rule_matches` | `POST /tailnet/{tailnet}/acl/preview` | type, previewFor, body |
| `tailscale_validate_and_test_policy_file` | `POST /tailnet/{tailnet}/acl/validate` | body |
| `tailscale_get_posture_integrations` | `GET /tailnet/{tailnet}/posture/integrations` |  |
| `tailscale_get_posture_integration` | `GET /posture/integrations/{id}` | id |
| `tailscale_delete_posture_integration` | `DELETE /posture/integrations/{id}` | id, confirm |
| `tailscale_list_users` | `GET /tailnet/{tailnet}/users` |  |
| `tailscale_get_user` | `GET /users/{userId}` | userId |
| `tailscale_update_user_role` | `POST /users/{userId}/role` | userId, body, confirm |
| `tailscale_approve_user` | `POST /users/{userId}/approve` | userId, confirm |
| `tailscale_suspend_user` | `POST /users/{userId}/suspend` | userId, confirm |
| `tailscale_restore_user` | `POST /users/{userId}/restore` | userId, confirm |
| `tailscale_delete_user` | `POST /users/{userId}/delete` | userId, confirm |
| `tailscale_get_contacts` | `GET /tailnet/{tailnet}/contacts` |  |
| `tailscale_update_contact` | `PATCH /tailnet/{tailnet}/contacts/{contactType}` | contactType, body, confirm |
| `tailscale_resend_contact_verification_email` | `POST /tailnet/{tailnet}/contacts/{contactType}/resend-verification-email` | contactType, confirm |
| `tailscale_list_webhooks` | `GET /tailnet/{tailnet}/webhooks` |  |
| `tailscale_get_webhook` | `GET /webhooks/{endpointId}` | endpointId |
| `tailscale_update_webhook` | `PATCH /webhooks/{endpointId}` | endpointId, body, confirm |
| `tailscale_delete_webhook` | `DELETE /webhooks/{endpointId}` | endpointId, confirm |
| `tailscale_test_webhook` | `POST /webhooks/{endpointId}/test` | endpointId, confirm |
| `tailscale_get_tailnet_settings` | `GET /tailnet/{tailnet}/settings` |  |
| `tailscale_update_tailnet_settings` | `PATCH /tailnet/{tailnet}/settings` | body, confirm |
| `tailscale_list_services` | `GET /tailnet/{tailnet}/services` |  |
| `tailscale_get_service` | `GET /tailnet/{tailnet}/services/{serviceName}` | serviceName |
| `tailscale_update_service` | `PUT /tailnet/{tailnet}/services/{serviceName}` | serviceName, body, confirm |
| `tailscale_delete_service` | `DELETE /tailnet/{tailnet}/services/{serviceName}` | serviceName, confirm |
| `tailscale_list_service_hosts` | `GET /tailnet/{tailnet}/services/{serviceName}/devices` | serviceName |
| `tailscale_get_service_device_approval` | `GET /tailnet/{tailnet}/services/{serviceName}/device/{deviceId}/approved` | serviceName, deviceId |
| `tailscale_update_service_device_approval` | `POST /tailnet/{tailnet}/services/{serviceName}/device/{deviceId}/approved` | serviceName, deviceId, body, confirm |
| `tailscale_list_oauth_apps` | `GET /tailnet/{tailnet}/oauth-apps` |  |
| `tailscale_get_oauth_app` | `GET /tailnet/{tailnet}/oauth-apps/{appId}` | appId |
| `tailscale_update_oauth_app` | `PUT /tailnet/{tailnet}/oauth-apps/{appId}` | appId, body, confirm |
| `tailscale_delete_oauth_app` | `DELETE /tailnet/{tailnet}/oauth-apps/{appId}` | appId, confirm |
| `tailscale_list_organization_tailnets` | `GET /organizations/{organization}/tailnets` | organization |

## Console-only operations

You can only do these in Tailscale's admin console:

- `deleteTailnet`: Deletes the whole network for good.
- `createKey`: Would give your AI app a new secret.
- `createOAuthApp`: Would give your AI app a new secret.
- `createWebhook`: Would give your AI app the secret that signs its messages.
- `rotateWebhookSecret`: Would give your AI app the secret that signs its messages.
- `acceptDeviceInvite`: Needs the secret code of an invite.
- `createPostureIntegration`: Needs the keys of another service.
- `updatePostureIntegration`: Can need the keys of another service.
- `setLogStreamingConfiguration`: Can need the password of the place that gets the logs.
- `createOrganizationTailnet`: Would give your AI app the first keys of the new network.
- `getAwsExternalId`: Shows an ID that links your network to AWS, which an AI app doesn't need.
- `validateAwsExternalId`: Is part of linking your network to AWS.
