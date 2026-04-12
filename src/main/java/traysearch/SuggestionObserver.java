package traysearch;

import javax.swing.JFrame;

public interface SuggestionObserver
{
    public JFrame getFrame();
    
    public void acceptCommand(Suggestion suggestion);

    public void autocomplete();
}
