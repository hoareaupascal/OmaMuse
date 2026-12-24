import { Component, type ErrorInfo, type ReactNode } from 'react'
import { AlertIcon } from '../components/Icons'

interface State {
  error: Error | null
}

/** Last-resort recovery surface: a render failure shows the app's error state
 *  instead of a blank WebView. */
export class ErrorBoundary extends Component<{ children: ReactNode }, State> {
  state: State = { error: null }

  static getDerivedStateFromError(error: Error): State {
    return { error }
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error('OmaMuse render error', error, info.componentStack)
  }

  render() {
    if (this.state.error) {
      return (
        <div className="fatal-state" role="alert">
          <span className="empty-icon" aria-hidden>
            <AlertIcon width={22} height={22} />
          </span>
          <h1>Something went wrong</h1>
          <p>The OmaMuse interface could not be rendered. Reloading usually clears it.</p>
          <pre className="fatal-detail">{this.state.error.message}</pre>
          <button type="button" className="ghost-btn" onClick={() => window.location.reload()}>
            Reload
          </button>
        </div>
      )
    }

    return this.props.children
  }
}
