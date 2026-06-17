import React, { Component, ReactNode, ErrorInfo } from 'react';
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
}

class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  constructor(props: ErrorBoundaryProps) {
    super(props);
    this.state = { hasError: false, error: null, errorInfo: null };
  }

  static getDerivedStateFromError(error: Error): Partial<ErrorBoundaryState> {
    return { hasError: true, error };
  }

  componentDidCatch(error: Error, errorInfo: ErrorInfo): void {
    this.setState({ errorInfo });

    // Log to console
    console.error('[ErrorBoundary] Caught render error:', error);
    console.error('[ErrorBoundary] Component stack:', errorInfo.componentStack);

    // Log to telemetry service
    trackError(error, 'ErrorBoundary', ['react', 'render-error']);

    // Call custom onError handler if provided
    if (this.props.onError) {
      try {
        this.props.onError(error, errorInfo);
      } catch (handlerError) {
        console.error('[ErrorBoundary] onError handler threw:', handlerError);
      }
    }
  }

  handleTryAgain = (): void => {
    this.setState({ hasError: false, error: null, errorInfo: null });
  };

  handleCopyDetails = (): void => {
    const { error, errorInfo } = this.state;
    const details = [
      error?.message || 'Unknown error',
      error?.stack || 'No stack trace',
      errorInfo?.componentStack || 'No component stack',
    ].join('\n\n');

    if (navigator.clipboard?.writeText) {
      navigator.clipboard.writeText(details).catch(() => {
        console.error('[ErrorBoundary] Failed to copy error details to clipboard');
      });
    }
  };

  render(): ReactNode {
    const { hasError, error } = this.state;
    const { children, fallback } = this.props;

    if (hasError) {
      // If custom fallback is provided, use it
      if (fallback) {
        try {
          return fallback;
        } catch (fallbackError) {
          console.error('[ErrorBoundary] Fallback UI threw:', fallbackError);
          return <div>Something went very wrong</div>;
        }
      }

      // Default fallback UI
      return (
        <div role="alert">
          <p>An error occurred while rendering this page.</p>
          <p>{error?.message || 'Unknown error'}</p>
          <button onClick={this.handleTryAgain}>Try Again</button>
          <button onClick={this.handleCopyDetails}>Copy Error Details</button>
        </div>
      );
    }

    return children;
  }
}

export default ErrorBoundary;
