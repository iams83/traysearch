package traysearch;

import java.awt.AWTException;
import java.awt.Desktop;
import java.awt.Frame;
import java.awt.SystemTray;
import java.awt.TrayIcon;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.awt.event.MouseAdapter;
import java.awt.event.MouseEvent;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.util.logging.Level;
import java.util.logging.Logger;

import javax.swing.JDialog;
import javax.swing.JMenuItem;
import javax.swing.JOptionPane;
import javax.swing.JPopupMenu;
import javax.swing.UIManager;
import javax.swing.UnsupportedLookAndFeelException;
import org.jnativehook.GlobalScreen;
import org.jnativehook.NativeHookException;
import org.jnativehook.keyboard.NativeKeyEvent;
import org.jnativehook.keyboard.NativeKeyListener;
import traysearch.file.FileShortcutsAutocompleter;
import traysearch.rsrc.Resources;
import traysearch.web.WebShortcutsAutocompleter;

public class TraySearch
{
    public final static String VERSION = "5.6.0"; //$NON-NLS-1$

    private static final int PORT = 52462;

    static public void main(String[] args) throws IOException
    {
        try
        {
            UIManager.setLookAndFeel(UIManager.getSystemLookAndFeelClassName());
        }
        catch (ClassNotFoundException | InstantiationException
                | IllegalAccessException | UnsupportedLookAndFeelException e)
        {
            e.printStackTrace(System.err);
        }
        
        AppAlreadyOpenedVerifier appAlreadyOpenedVerifier = 
                new AppAlreadyOpenedVerifier(PORT, Messages.getString("TraySearch.AlreadyOpened"));
        
        if (!appAlreadyOpenedVerifier.verify())
        {
            System.out.println("Closing this instance as application is already opened.");
            
            return;
        }
        
        // Get the logger for "org.jnativehook" and set the level to off.
        Logger logger = Logger.getLogger(GlobalScreen.class.getPackage().getName());
        logger.setLevel(Level.OFF);

        // Don't forget to disable the parent handlers.
        logger.setUseParentHandlers(false);

        try
        {
            GlobalScreen.registerNativeHook();
        }
        catch (NativeHookException ex)
        {
            SearchDialog.showMessageDialog(null, ex);
            System.exit(1);
        }

        if (!SystemTray.isSupported())
        {
            SearchDialog.showMessageDialog(null, 
                    new RuntimeException(Messages.getString("TraySearch.ProblemAddingTrayIcon"))); //$NON-NLS-1$
            System.exit(0);
        }

        TraySearch traySearch = new TraySearch();
        
        appAlreadyOpenedVerifier.setTrayIcon(traySearch.trayIcon);
    }
    
    final private TrayIcon trayIcon = new TrayIcon(Resources.AppIconMini.getImage(), 
            Messages.getString("TraySearch.Title")); //$NON-NLS-1$
    
    final private History history = new History();

    final private SearchDialog searchDialog = new SearchDialog(this, this.history);

    public TraySearch() throws IOException
    {
        this.history.loadHistory();
        
        Configuration.loadPreferences();
        
        FileShortcutsAutocompleter.loadConfigFile();
        
        WebShortcutsAutocompleter.loadConfigFile();

        searchDialog.setIconImage(Resources.AppIcon.getImage());

        trayIcon.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                TraySearch.this.searchDialog.exec();
            }
        });

        JMenuItem closeMenuItem = new JMenuItem(Messages.getString("TraySearch.Close")); //$NON-NLS-1$
        
        closeMenuItem.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                TraySearch.this.close();
            }
        });

        JMenuItem referenceMenuItem = new JMenuItem(Messages.getString("TraySearch.Reference")); //$NON-NLS-1$
        
        referenceMenuItem.setIcon(Resources.HelpIcon);
        
        referenceMenuItem.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                try
                {
                    HelpWindow helpWindow = new HelpWindow(TraySearch.class.getResourceAsStream("/traysearch/doc/index.html"));

                    helpWindow.setTitle(Messages.getString("TraySearch.Reference.Title")); //$NON-NLS-1$
                    helpWindow.setIconImage(Resources.AppIcon.getImage());
                    helpWindow.setSize(850, 400);
                    helpWindow.setVisible(true);
                }
                catch (IOException ex)
                {
                    SearchDialog.showMessageDialog(null, new RuntimeException(Messages.getString("TraySearch.ProblemAddingTrayIcon"))); //$NON-NLS-1$
                    
                    System.exit(0);
                }
            }
        });

        JMenuItem aboutTraySearchMenuItem = new JMenuItem(Messages.getString("TraySearch.About")); //$NON-NLS-1$
        
        aboutTraySearchMenuItem.setIcon(Resources.LavandaIconMini);
        
        aboutTraySearchMenuItem.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                JOptionPane jp = new JOptionPane(Messages.getString("TraySearch.About")); 
                jp.setMessageType(JOptionPane.INFORMATION_MESSAGE);
                jp.setMessage(
                        Messages.getString("TraySearch.Title") + " " + TraySearch.VERSION + ", " +
                        Messages.getString("TraySearch.CreatedBy") + "\n" + //$NON-NLS-1$ //$NON-NLS-2$
                        Messages.getString("TraySearch.LicensedUnder") + "\n");
                jp.setIcon(Resources.LavandaIcon);
                
                JDialog dialog = jp.createDialog(null, Messages.getString("TraySearch.About"));
                ((Frame)dialog.getParent()).setIconImage((Resources.AppIcon).getImage());  
                dialog.setResizable(true);
                dialog.pack();
                dialog.setVisible(true);
            }
        });

        JMenuItem openTraySearchPreferencesFileMenuItem = new JMenuItem(Messages.getString("TraySearch.OpenPreferencesFile")); //$NON-NLS-1$
        
        openTraySearchPreferencesFileMenuItem.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                try
                {
                	if (Configuration.TRAY_SEARCH_PREFERENCES_FILE.canRead())
                	{
                		Desktop.getDesktop().open(Configuration.TRAY_SEARCH_PREFERENCES_FILE);	
                	}
                	else
                	{
                		SearchDialog.showMessageDialog(null, 
                				new FileNotFoundException(Configuration.TRAY_SEARCH_PREFERENCES_FILE.toString()));
                	}
                }
                catch (IOException e1)
                {
                    SearchDialog.showMessageDialog(null, e1);
                }
            }
        });
        
        JMenuItem clearHistoryFileMenuItem = new JMenuItem(Messages.getString("TraySearch.ClearHistory")); //$NON-NLS-1$
        
        clearHistoryFileMenuItem.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                TraySearch.this.history.clear();
            }
        });
        
        final JPopupMenu popup = new JPopupMenu();

        for (JMenuItem menuItem : AutocompleterWorker.getSystemTrayMenuItems())
            popup.add(menuItem);

        popup.addSeparator();
        
        popup.add(openTraySearchPreferencesFileMenuItem);
        popup.add(clearHistoryFileMenuItem);
        
        popup.addSeparator();
        
        popup.add(referenceMenuItem);
        popup.add(aboutTraySearchMenuItem);
        popup.add(closeMenuItem);

        this.trayIcon.addMouseListener(new MouseAdapter()
        {
            @Override
            public void mouseReleased(MouseEvent e)
            {
                if (e.isPopupTrigger())
                {
                    popup.setLocation(e.getX(), e.getY());
                    popup.setInvoker(popup);
                    popup.setVisible(true);
                    popup.setLocation(e.getX() - popup.getWidth(), e.getY() - popup.getHeight());
                }
            }
        });            
        
        try 
        {
            SystemTray.getSystemTray().add(this.trayIcon);
        }
        catch (AWTException e)
        {
            SearchDialog.showMessageDialog(null, new RuntimeException(Messages.getString("TraySearch.ProblemAddingTrayIcon"))); //$NON-NLS-1$
            
            System.exit(0);
        }

        GlobalScreen.addNativeKeyListener(new NativeKeyListener()
        {
            final static int KEY_CODE_WINDOWS = 3675;
            final static int KEY_CODE_Z = 44;
            
            final static long MAX_MILLIS_ELAPSED_TIME_SINCE_WINDOWS_KEY = 5000;
            
            long presingWindowsKey;
            
            @Override
            public void nativeKeyTyped(NativeKeyEvent e) { }
            
            @Override
            public void nativeKeyPressed(NativeKeyEvent e)
            {
                if (e.getKeyCode() == KEY_CODE_WINDOWS)
                {
                    this.presingWindowsKey = System.currentTimeMillis();
                }
                else if (e.getKeyCode() == KEY_CODE_Z)
                {
                    long elapsedTimeSinceWindowsKey = System.currentTimeMillis() - this.presingWindowsKey;
                    
                    if (elapsedTimeSinceWindowsKey < MAX_MILLIS_ELAPSED_TIME_SINCE_WINDOWS_KEY)
                        TraySearch.this.searchDialog.exec();
                }
            }
            
            @Override
            public void nativeKeyReleased(NativeKeyEvent e)
            {
                if (e.getKeyCode() == KEY_CODE_WINDOWS)
                    this.presingWindowsKey = 0;
            }
        });
        
        System.out.println("Ready!");
    }

    public void close()
    {
        Configuration.savePreferences();
        
        this.history.saveHistory();
        
        this.trayIcon.displayMessage(null, Messages.getString("TraySearch.Bye"), TrayIcon.MessageType.NONE); //$NON-NLS-1$

        try
        {
            Thread.sleep(2000);
        }
        catch (InterruptedException e1)
        {
            SearchDialog.showMessageDialog(null, e1);
        }
        
        System.exit(0);
    }
}
