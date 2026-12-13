export function AppFooter({ disclaimer }: { disclaimer: string }) {
  return <footer className="app-footer"><span>VitalGraph AI <b>·</b> schema v1</span><span>{disclaimer}</span><span>Human review required</span></footer>
}
