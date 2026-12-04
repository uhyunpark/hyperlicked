"use client";

/**
 * WebSocket Hook - Real-time data integration for trading UI
 *
 * This module is split into three focused parts:
 * - types.ts: TypeScript interfaces for all WebSocket messages
 * - handlers.ts: Message handlers for each event type
 * - useWebSocketConnection.ts: Connection lifecycle and reconnect logic
 *
 * @see lib/websocket/types.ts
 * @see lib/websocket/handlers.ts
 * @see lib/websocket/useWebSocketConnection.ts
 */

// Re-export the main hook from the websocket module
export { useWebSocketConnection as useWebSocket } from "./websocket";
