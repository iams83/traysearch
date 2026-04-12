package traysearch;

import java.awt.event.KeyAdapter;
import java.awt.event.KeyEvent;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;

import javax.swing.JEditorPane;
import javax.swing.JFrame;
import javax.swing.JScrollPane;
import javax.swing.border.EmptyBorder;

import traysearch.rsrc.Resources;

@SuppressWarnings("serial")
public class HelpWindow extends JFrame
{
    public HelpWindow(InputStream document) throws IOException
    {
        BufferedReader br = new BufferedReader(new InputStreamReader(document)); //$NON-NLS-1$
        
        StringBuffer helpFile = new StringBuffer();
        
        String line;
        
        while ((line = br.readLine()) != null)
            helpFile.append(line + "\n");
        
        JEditorPane editorPane = new JEditorPane();
        editorPane.setEditable(false);
        editorPane.setBorder(new EmptyBorder(10, 10, 10, 10));

        editorPane.setContentType("text/html");
        editorPane.setText(helpFile.toString());
        editorPane.setCaretPosition(0);
        
        this.add(new JScrollPane(editorPane));
        this.setIconImage(Resources.HelpIcon.getImage());
        this.setLocationByPlatform(true);
        
        KeyAdapter escapeKeyListener = new KeyAdapter()
        {
            @Override
            public void keyReleased(KeyEvent e)
            {
                if (e.getKeyCode() == KeyEvent.VK_ESCAPE)
                    HelpWindow.this.setVisible(false);
            }
        };
        
        editorPane.addKeyListener(escapeKeyListener);
        this.addKeyListener(escapeKeyListener);
    }
}
