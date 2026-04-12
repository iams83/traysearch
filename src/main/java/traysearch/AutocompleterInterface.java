package traysearch;

import javax.swing.JFrame;
import javax.swing.JMenuItem;

public interface AutocompleterInterface
{
    void autocomplete(Autocompleter autocompleter, String text, JFrame parent);

    String getPrefix();
    
    Suggestion validate(String text, JFrame parent);

    JMenuItem getSystemTrayMenuItem();
}
