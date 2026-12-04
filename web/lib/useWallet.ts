"use client";

/**
 * Wallet Hook - Composable wallet integration for EIP-712 signing
 *
 * This module is split into three focused hooks:
 * - useWalletConnection: Connection/disconnect, event listeners, network switching
 * - useWalletSigning: EIP-712 signing for orders and cancels
 * - useAgentKeyHook: Agent key management for gasless trading
 *
 * @see lib/wallet/useWalletConnection.ts
 * @see lib/wallet/useWalletSigning.ts
 * @see lib/wallet/useAgentKeyHook.ts
 */

export type {
  CancelToSign,
  CancelTriggerOrderToSign,
  LocalWalletState,
  OrderToSign,
  TriggerOrderToSign,
  WalletState,
} from "./wallet";
// Re-export the composed hook and types from the wallet module
export {
  EIP712_CANCEL_TRIGGER_ORDER_TYPES,
  EIP712_CANCEL_TYPES,
  EIP712_DELEGATION_TYPES,
  EIP712_DOMAIN,
  EIP712_ORDER_TYPES,
  EIP712_TRIGGER_ORDER_TYPES,
  useWallet,
} from "./wallet";
