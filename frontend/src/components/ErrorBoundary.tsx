import React, { Component, ErrorInfo, ReactNode } from 'react';
import { trackError } from '../services/telemetry';

interface ErrorBoundaryProps {
  children: ReactNode;
  fallback?: ReactNode;
  onError?: (error: Error, errorInfo: ErrorInfo) => void;
}

interface ErrorBoundaryState {
  hasError: boolean;
  error: Error | null;
  errorInfo: ErrorInfo | null;
  renderError: boolean;
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  constructor(props: ErrorBoundaryProps) {
    super(props);
    this.state = {
      hasError: false,
      error: null,
      errorInfo: null,
      renderError: false,
    };
  }

  static getDerivedStateFromError(error: Error): Partial<ErrorBoundaryState> {
    return { hasError: true, error };
  }

  componentDidCatch(error: Error, errorInfo: ErrorInfo): void {
    this.setState({ errorInfo });

    // Log to console.error
    console.error('[ErrorBoundary] Caught render error:', error);
    console.error('[ErrorBoundary] Component stack:', errorInfo.componentStack);

    // Log to telemetry service
    try {
      trackError(error, 'ErrorBoundary', ['error-boundary', 'render-error']);
    } catch (telemetryErr) {
      // Telemetry failure must not break the error boundary
      console.error('[ErrorBoundary] Telemetry logging failed:', telemetryErr);
    }

    // Call optional onError callback
    if (this.props.onError) {
      try {
        this.props.onError(error, errorInfo);
      } catch (callbackErr) {
        // Callback failure must not break the error boundary
        console.error('[ErrorBoundary] onError callback failed:', callbackErr);
      }
    }
  }

  handleTryAgain = (): void => {
    this.setState({
      hasError: false,
      error: null,
      errorInfo: null,
      renderError: false,
    });
  };

  handleCopyDetails = (): void => {
    const { error, errorInfo } = this.state;
    const details = [
      error?.message || 'Unknown error',
      error?.stack || '',
      errorInfo?.componentStack || '',
    ].join('\n\n');

    navigator.clipboard.writeText(details).catch(() => {
      // Clipboard copy failed silently — don't throw from error boundary
    });
  };

  render(): ReactNode {
    if (this.state.hasError) {
      // If custom fallback was provided, try to render it
      if (this.props.fallback) {
        try {
          return this.props.fallback;
        } catch {
          // Fallback UI itself failed — show minimal message
          return (
            <div style={{ padding: 24, textAlign: 'center', color: '#94a3b8' }}>
              Something went very wrong
            </div>
          );
        }
      }

      // Default fallback UI
      return (
        <div
          style={{
            padding: 24,
            margin: 16,
            border: '1px solid #ef4444',
            borderRadius: 8,
            background: 'rgba(239, 68, 68, 0.1)',
            color: '#f8fafc',
          }}
        >
          <h3 style={{ marginTop: 0, color: '#f87171' }}>Something went wrong</h3>
          <p style={{ color: '#94a3b8', fontSize: 14 }}>
            {this.state.error?.message || 'An unexpected error occurred during rendering.'}
          </p>
          <div style={{ display: 'flex', gap: 8, marginTop: 16 }}>
            <button
              onClick={this.handleTryAgain}
              style={{
                padding: '8px 16px',
                background: '#3b82f6',
                border: 'none',
                borderRadius: 6,
                color: '#fff',
                cursor: 'pointer',
                fontSize: 13,
                fontWeight: 600,
              }}
            >
              Try Again
            </button>
            <button
              onClick={this.handleCopyDetails}
              style={{
                padding: '8px 16px',
                background: 'transparent',
                border: '1px solid #334155',
                borderRadius: 6,
                color: '#94a3b8',
                cursor: 'pointer',
                fontSize: 13,
              }}
            >
              Copy Error Details
            </button>
          </div>
        </div>
      );
    }

    return this.props.children;
  }
}

export default ErrorBoundary;
